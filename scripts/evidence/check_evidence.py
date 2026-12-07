#!/usr/bin/env python3
"""証跡レコード（evidence-v0）の検査（Issue E23-03）．

  python3 scripts/evidence/check_evidence.py <record.json>...
  python3 scripts/evidence/check_evidence.py --local-identity <record.json>...

検査は2段である．

  1. スキーマ検査: docs/schemas/evidence-v0.schema.json（JSON Schema 2020-12）で検証する．
     必須項目・値域・絶対パス・個人情報らしき文字列（メール・トークン）の拒否を含む．
  2. 意味検査: JSON Schema で書けない規則を検査する（docs/architecture/evidence.md §5）．
     - S-1 全体の result が commands の結果から規則どおりに決まっている
           （failed > error > timeout > not_run > passed）
     - S-2 process の passed は exit_code が expected_exit_code（既定0）と一致する
     - S-3 開始 <= 終了．コマンドの時刻は記録の時刻の範囲内
     - S-4 run_id の日付が started_at の日付と一致し，issue があれば run_id に小文字のキーを含む
     - S-5 commands の id が一意
     - S-6 全ての文字列（キーを含む）に絶対パスがない（スキーマの規則をキーにも適用する）
     - S-7 （--local-identity 指定時）実行環境のユーザー名・ホスト名を含まない

終了コード: 0 = 全て合格，1 = 不合格のレコードがある，2 = 入力・スキーマの読み込み失敗．
依存: jsonschema（版は scripts/evidence/requirements.txt に固定）．
"""

from __future__ import annotations

import argparse
import getpass
import json
import re
import socket
import sys
from datetime import datetime
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SCHEMA = REPO_ROOT / "docs" / "schemas" / "evidence-v0.schema.json"

# Priority when several commands did not pass (evidence/README.md section 4.2).
RESULT_PRIORITY = ["failed", "error", "timeout", "not_run"]


class InputError(Exception):
    pass


def load_schema(path: Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise InputError(f"cannot read schema {path.name}: {exc}") from exc


def make_validator(schema: dict):
    try:
        import jsonschema
    except ImportError as exc:  # pragma: no cover - environment dependent
        raise InputError("python package 'jsonschema' is required (see scripts/evidence/requirements.txt)") from exc
    cls = jsonschema.Draft202012Validator
    cls.check_schema(schema)
    return cls(schema)


def pointer(parts) -> str:
    return "/" + "/".join(str(p) for p in parts)


def schema_errors(validator, record) -> list[str]:
    out = []
    for err in sorted(validator.iter_errors(record), key=lambda e: list(map(str, e.absolute_path))):
        msg = err.message
        if len(msg) > 300:
            msg = msg[:300] + "..."
        out.append(f"schema {pointer(err.absolute_path)}: {msg} (rule: {'/'.join(map(str, err.schema_path))})")
    return out


def parse_ts(value: str) -> datetime:
    return datetime.fromisoformat(value.replace("Z", "+00:00"))


def expected_result(commands: list[dict]) -> str:
    results = {c.get("result") for c in commands}
    for r in RESULT_PRIORITY:
        if r in results:
            return r
    return "passed"


def iter_strings(node, path=()):
    if isinstance(node, dict):
        for k, v in node.items():
            yield path + (k,), k, True
            yield from iter_strings(v, path + (k,))
    elif isinstance(node, list):
        for i, v in enumerate(node):
            yield from iter_strings(v, path + (i,))
    elif isinstance(node, str):
        yield path, node, False


def local_identity() -> list[str]:
    names = set()
    try:
        names.add(getpass.getuser())
    except Exception:  # noqa: BLE001 - best effort
        pass
    host = socket.gethostname()
    if host:
        names.add(host)
        names.add(host.split(".")[0])
    return sorted(n for n in names if n and len(n) >= 3)


def semantic_errors(record: dict, abs_re: re.Pattern, identities: list[str]) -> list[str]:
    out = []
    commands = record.get("commands") or []

    # S-1
    want = expected_result(commands)
    if record.get("result") != want:
        out.append(f"semantic /result: is {record.get('result')!r} but commands give {want!r} "
                   f"; priority failed > error > timeout > not_run > passed (S-1)")

    # S-2
    for i, c in enumerate(commands):
        if c.get("execution") == "process" and c.get("result") == "passed":
            exp = c.get("expected_exit_code", 0)
            if c.get("exit_code") != exp:
                out.append(f"semantic /commands/{i}/exit_code: {c.get('exit_code')!r} != expected_exit_code {exp!r} "
                           f"for a passed command (S-2)")

    # S-3
    try:
        rs, rf = parse_ts(record["started_at"]), parse_ts(record["finished_at"])
        if rf < rs:
            out.append("semantic /finished_at: earlier than started_at (S-3)")
        for i, c in enumerate(commands):
            cs = parse_ts(c["started_at"]) if c.get("started_at") else None
            cf = parse_ts(c["finished_at"]) if c.get("finished_at") else None
            if cs and cf and cf < cs:
                out.append(f"semantic /commands/{i}/finished_at: earlier than started_at (S-3)")
            for name, t in (("started_at", cs), ("finished_at", cf)):
                if t and not (rs <= t <= rf):
                    out.append(f"semantic /commands/{i}/{name}: outside the record's started_at..finished_at (S-3)")
    except (KeyError, TypeError, ValueError) as exc:
        out.append(f"semantic /started_at: cannot compare timestamps ({exc}) (S-3)")

    # S-4
    run_id = record.get("run_id") or ""
    started = record.get("started_at") or ""
    if run_id[:10] != started[:10]:
        out.append(f"semantic /run_id: date part {run_id[:10]!r} != started_at date {started[:10]!r} (S-4)")
    issue = record.get("issue")
    if isinstance(issue, str) and not run_id[10:].startswith("-" + issue.lower() + "-"):
        out.append(f"semantic /run_id: must be <date>-{issue.lower()}-<description> because issue is {issue} (S-4)")

    # S-5
    ids = [c.get("id") for c in commands]
    dups = sorted({x for x in ids if ids.count(x) > 1 and x is not None})
    if dups:
        out.append(f"semantic /commands: duplicate id {dups} (S-5)")

    # S-6, S-7
    for path, s, is_key in iter_strings(record):
        where = pointer(path) + (" (key)" if is_key else "")
        if abs_re.search(s):
            out.append(f"semantic {where}: contains an absolute path (S-6)")
        for ident in identities:
            if re.search(r"(?<![A-Za-z0-9])" + re.escape(ident) + r"(?![A-Za-z0-9])", s, re.IGNORECASE):
                out.append(f"semantic {where}: contains the local user or host name (S-7)")
    return out


def check_record(record, validator, abs_re, identities) -> list[str]:
    errors = schema_errors(validator, record)
    if not isinstance(record, dict):
        return errors or ["schema /: not an object"]
    if errors:
        # Semantic checks assume a schema-valid record; still run the absolute-path and identity walk.
        errors += [e for e in semantic_errors_safe(record, abs_re, identities) if "(S-6)" in e or "(S-7)" in e]
        return errors
    return semantic_errors(record, abs_re, identities)


def semantic_errors_safe(record, abs_re, identities) -> list[str]:
    try:
        return semantic_errors(record, abs_re, identities)
    except Exception:  # noqa: BLE001 - malformed record; schema errors already reported
        return [f"semantic {pointer(p)}: contains an absolute path (S-6)"
                for p, s, _ in iter_strings(record) if abs_re.search(s)]


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("records", nargs="+", type=Path, help="evidence-v0 JSON files")
    ap.add_argument("--schema", type=Path, default=DEFAULT_SCHEMA)
    ap.add_argument("--local-identity", action="store_true",
                    help="also reject the local user name and host name (S-7). Use when writing records locally.")
    args = ap.parse_args(argv)

    try:
        schema = load_schema(args.schema)
        validator = make_validator(schema)
        abs_re = re.compile(schema["$defs"]["noAbsolutePath"]["not"]["pattern"])
    except InputError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 2
    except Exception as exc:  # noqa: BLE001 - invalid schema
        print(f"error: invalid schema: {exc}", file=sys.stderr)
        return 2

    identities = local_identity() if args.local_identity else []
    status = 0
    for path in args.records:
        try:
            record = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError, UnicodeDecodeError) as exc:
            print(f"{path}: error: cannot read: {exc}", file=sys.stderr)
            return 2
        errors = check_record(record, validator, abs_re, identities)
        if errors:
            status = 1
            for e in errors:
                print(f"{path}: {e}")
        else:
            print(f"{path}: ok")
    return status


if __name__ == "__main__":
    sys.exit(main())
