#!/usr/bin/env python3
"""要求レジストリ（requirements-v0）の機械検査（Issue E23-01，ADR-0012）．

単独検査（常に実行）:
  S1. YAMLとして読める．重複キー・アンカー・エイリアス・タグを含まない
  S2. スキーマ docs/schemas/requirements-v0.schema.json に適合する
  S3. document.id がファイル名（拡張子を除く）と一致する
  S4. id が全レジストリを通して一意である（重複の検出）
  S5. id が parent + "." + 枝番 の形で，parent が docs/planning/requirements.json に存在する
  S6. statement_sha256 が statement（NFC正規化，UTF-8）のSHA-256と一致する
  S7. deprecated.superseded_by の参照先が存在し，廃止されていない
  S8. source.table を持つ要求について，原典の表と一致する
      （active は表に同じ本文・検証方法で載る．draft・deprecated は表に載らない．
       表の要求IDは全てレジストリに active で登録されている）

基準リビジョンとの比較（--base REF を指定したとき）:
  B1. 基準にあった id を削除していない（廃止は status: deprecated で残す）
  B2. 基準で deprecated だった id を active・draft に戻していない（再利用・復活の禁止）
  B3. 基準で deprecated だった要求の statement を変えていない
  B4. statement を変えたら version を基準の版+1にしている．変えていなければ version を変えていない
  B5. 追加・変更・廃止された要求を「要レビュー」として一覧にする（--summary でMarkdownを書き出す）

終了コード: 0 = 合格，1 = 不合格，2 = 入力の読み込み失敗・依存ライブラリの不足．
依存: PyYAML，jsonschema（scripts/registry/requirements.txt で版を固定）．
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
import unicodedata
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

try:
    import yaml
    from jsonschema import Draft202012Validator
except ImportError as exc:  # pragma: no cover - exercised only without dependencies
    print(f"依存ライブラリがない: {exc}．pip install -r scripts/registry/requirements.txt を実行する", file=sys.stderr)
    sys.exit(2)

REPO_ROOT = Path(__file__).resolve().parents[2]
REGISTRY_DIR = "requirements"
SCHEMA_PATH = "docs/schemas/requirements-v0.schema.json"
PLANNING_REQUIREMENTS = "docs/planning/requirements.json"


class InputError(Exception):
    """入力ファイルを読めない（終了コード2）．"""


# --------------------------------------------------------------------------- YAML


class _StrictLoader(yaml.SafeLoader):
    """重複キー・アンカー・エイリアス・明示タグを拒否する SafeLoader．"""


def _construct_mapping(loader: _StrictLoader, node: yaml.MappingNode, deep: bool = False) -> dict:
    mapping: dict = {}
    for key_node, value_node in node.value:
        key = loader.construct_object(key_node, deep=deep)
        if key in mapping:
            raise yaml.constructor.ConstructorError(
                None, None, f"重複したキー '{key}'", key_node.start_mark
            )
        mapping[key] = loader.construct_object(value_node, deep=deep)
    return mapping


_StrictLoader.add_constructor(yaml.resolver.BaseResolver.DEFAULT_MAPPING_TAG, _construct_mapping)


def load_yaml(text: str, label: str) -> Any:
    for event in yaml.parse(text, Loader=yaml.SafeLoader):
        if isinstance(event, yaml.AliasEvent) or getattr(event, "anchor", None):
            raise InputError(f"{label}: アンカー・エイリアスは使わない（行 {event.start_mark.line + 1}）")
        if getattr(event, "tag", None):  # parse events carry a tag only when it is written explicitly
            raise InputError(f"{label}: 明示タグは使わない（行 {event.start_mark.line + 1}）")
    try:
        return yaml.load(text, Loader=_StrictLoader)  # noqa: S506 - SafeLoader subclass
    except yaml.YAMLError as exc:
        raise InputError(f"{label}: YAMLとして読めない: {exc}") from exc


# --------------------------------------------------------------------------- helpers


def statement_sha256(statement: str) -> str:
    return hashlib.sha256(unicodedata.normalize("NFC", statement).encode("utf-8")).hexdigest()


def parse_marked_table(text: str, name: str) -> list[list[str]]:
    """<!-- name:begin --> と <!-- name:end --> の間の Markdown 表を，見出しを除いた行のリストで返す．"""
    m = re.search(rf"<!-- {re.escape(name)}:begin -->(.*?)<!-- {re.escape(name)}:end -->", text, re.S)
    if not m:
        raise InputError(f"表マーカー '{name}' がない")
    rows = []
    for line in m.group(1).strip().splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if all(re.fullmatch(r":?-+:?", c) for c in cells):
            continue
        rows.append(cells)
    return rows[1:]


@dataclass
class Registry:
    path: str  # repository-relative
    data: dict


@dataclass
class Result:
    errors: list[str] = field(default_factory=list)
    review: list[str] = field(default_factory=list)


def _load_schema(root: Path) -> Draft202012Validator:
    try:
        schema = json.loads((root / SCHEMA_PATH).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise InputError(f"{SCHEMA_PATH}: 読めない: {exc}") from exc
    Draft202012Validator.check_schema(schema)
    return Draft202012Validator(schema)


def _load_parent_ids(root: Path) -> set[str]:
    try:
        data = json.loads((root / PLANNING_REQUIREMENTS).read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise InputError(f"{PLANNING_REQUIREMENTS}: 読めない: {exc}") from exc
    return {r["id"] for r in data.get("requirements", [])}


def discover(root: Path) -> list[str]:
    d = root / REGISTRY_DIR
    if not d.is_dir():
        return []
    return sorted(f"{REGISTRY_DIR}/{p.name}" for p in d.glob("*.yaml"))


def load_registry_files(root: Path, paths: list[str]) -> list[Registry]:
    regs = []
    for rel in paths:
        p = root / rel
        try:
            text = p.read_text(encoding="utf-8")
        except OSError as exc:
            raise InputError(f"{rel}: 読めない: {exc}") from exc
        regs.append(Registry(rel, load_yaml(text, rel)))
    return regs


def _entries(reg: Registry) -> list[dict]:
    reqs = reg.data.get("requirements") if isinstance(reg.data, dict) else None
    return [r for r in reqs if isinstance(r, dict)] if isinstance(reqs, list) else []


# --------------------------------------------------------------------------- standalone checks


def check_standalone(root: Path, regs: list[Registry]) -> Result:
    res = Result()
    validator = _load_schema(root)
    parents = _load_parent_ids(root)
    seen: dict[str, str] = {}
    all_entries: dict[str, dict] = {}
    schema_ok: list[Registry] = []

    for reg in regs:
        errs = sorted(validator.iter_errors(reg.data), key=lambda e: list(e.absolute_path))
        for e in errs:
            loc = "/".join(str(x) for x in e.absolute_path) or "(root)"
            res.errors.append(f"{reg.path}: S2 スキーマ違反 {loc}: {e.message}")
        if errs:
            continue
        schema_ok.append(reg)
        stem = Path(reg.path).stem
        if reg.data["document"]["id"] != stem:
            res.errors.append(f"{reg.path}: S3 document.id '{reg.data['document']['id']}' がファイル名 '{stem}' と一致しない")
        for r in _entries(reg):
            rid = r["id"]
            if rid in seen:
                res.errors.append(f"{reg.path}: S4 要求ID '{rid}' が重複している（先の定義: {seen[rid]}）")
                continue
            seen[rid] = reg.path
            all_entries[rid] = r
            if not rid.startswith(r["parent"] + "."):
                res.errors.append(f"{reg.path}: S5 要求ID '{rid}' が親ID '{r['parent']}' の枝番ではない")
            if r["parent"] not in parents:
                res.errors.append(f"{reg.path}: S5 親ID '{r['parent']}'（{rid}）が {PLANNING_REQUIREMENTS} にない")
            if statement_sha256(r["statement"]) != r["statement_sha256"]:
                res.errors.append(
                    f"{reg.path}: S6 '{rid}' の statement_sha256 が本文と一致しない．本文を変えた場合は version を上げ，"
                    f"statement_sha256 を {statement_sha256(r['statement'])} に更新してレビューを受ける"
                )

    for rid, r in all_entries.items():
        for target in r.get("deprecated", {}).get("superseded_by", []):
            t = all_entries.get(target)
            if t is None:
                res.errors.append(f"S7 '{rid}' の superseded_by '{target}' が存在しない")
            elif t["status"] == "deprecated":
                res.errors.append(f"S7 '{rid}' の superseded_by '{target}' は廃止済みである")

    _check_source_tables(root, schema_ok, res)
    return res


def _check_source_tables(root: Path, regs: list[Registry], res: Result) -> None:
    groups: dict[tuple[str, str], list[tuple[str, dict]]] = {}
    for reg in regs:
        for r in _entries(reg):
            table = r["source"].get("table")
            if table:
                groups.setdefault((r["source"]["path"], table), []).append((reg.path, r))
    for (src, table), items in sorted(groups.items()):
        try:
            text = (root / src).read_text(encoding="utf-8")
            rows = parse_marked_table(text, table)
        except (OSError, InputError) as exc:
            res.errors.append(f"S8 原典 {src} の表 '{table}' を読めない: {exc}")
            continue
        table_rows: dict[str, list[str]] = {}
        for cells in rows:
            if len(cells) < 3:
                res.errors.append(f"S8 {src} 表 '{table}': 列が足りない行 {cells}")
                continue
            if cells[0] in table_rows:
                res.errors.append(f"S8 {src} 表 '{table}': 要求ID '{cells[0]}' が表の中で重複している")
            table_rows[cells[0]] = cells
        registered = {r["id"]: (path, r) for path, r in items}
        for rid, (path, r) in registered.items():
            row = table_rows.get(rid)
            if r["status"] == "active":
                if row is None:
                    res.errors.append(f"{path}: S8 active の '{rid}' が {src} の表 '{table}' にない")
                    continue
                if row[1] != r["statement"]:
                    res.errors.append(f"{path}: S8 '{rid}' の statement が {src} の表と一致しない")
                if row[2] != r["verification"]["text"]:
                    res.errors.append(f"{path}: S8 '{rid}' の verification.text が {src} の表の検証方法と一致しない")
            elif row is not None:
                res.errors.append(f"{path}: S8 {r['status']} の '{rid}' が {src} の表 '{table}' に残っている")
        for rid in table_rows:
            if rid not in registered:
                res.errors.append(f"S8 {src} 表 '{table}' の要求ID '{rid}' がレジストリに登録されていない")


# --------------------------------------------------------------------------- base comparison


def _git(root: Path, *args: str) -> subprocess.CompletedProcess:
    return subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, encoding="utf-8")


def load_base(root: Path, ref: str) -> dict[str, tuple[str, dict]]:
    """基準リビジョンの全レジストリの要求を id -> (path, entry) で返す．"""
    if _git(root, "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}").returncode != 0:
        raise InputError(f"基準リビジョン '{ref}' が見つからない")
    ls = _git(root, "ls-tree", "--name-only", ref, f"{REGISTRY_DIR}/")
    if ls.returncode != 0:
        raise InputError(f"git ls-tree に失敗: {ls.stderr.strip()}")
    out: dict[str, tuple[str, dict]] = {}
    for rel in sorted(x for x in ls.stdout.splitlines() if x.endswith(".yaml")):
        show = _git(root, "show", f"{ref}:{rel}")
        if show.returncode != 0:
            raise InputError(f"git show {ref}:{rel} に失敗: {show.stderr.strip()}")
        data = load_yaml(show.stdout, f"{ref}:{rel}")
        for r in _entries(Registry(rel, data)):
            if isinstance(r.get("id"), str):
                out.setdefault(r["id"], (rel, r))
    return out


def check_against_base(base: dict[str, tuple[str, dict]], regs: list[Registry]) -> Result:
    res = Result()
    head: dict[str, tuple[str, dict]] = {}
    for reg in regs:
        for r in _entries(reg):
            if isinstance(r.get("id"), str):
                head.setdefault(r["id"], (reg.path, r))

    for rid, (bpath, b) in sorted(base.items()):
        if rid not in head:
            res.errors.append(f"B1 要求ID '{rid}'（基準: {bpath}）が削除された．削除せず status: deprecated にする")
            continue
        hpath, h = head[rid]
        changes = []
        if hpath != bpath:
            changes.append(f"ファイル移動 {bpath} → {hpath}")
        bstat, hstat = b.get("status"), h.get("status")
        if bstat == "deprecated" and hstat != "deprecated":
            res.errors.append(f"B2 廃止済みの要求ID '{rid}' を {hstat} に戻している（IDの再利用・復活は禁止．新しいIDを使う）")
        stmt_changed = b.get("statement") != h.get("statement")
        if bstat == "deprecated" and stmt_changed:
            res.errors.append(f"B3 廃止済みの要求ID '{rid}' の statement を変えている")
        bver, hver = b.get("version"), h.get("version")
        if isinstance(bver, int) and isinstance(hver, int):
            if stmt_changed and hver != bver + 1:
                res.errors.append(f"B4 '{rid}' の statement が変わったが version が {bver} → {hver}（{bver + 1} にする）")
            if not stmt_changed and hver != bver:
                res.errors.append(f"B4 '{rid}' の statement は変わっていないが version が {bver} → {hver} に変わった")
        if stmt_changed:
            changes.append(f"statement 変更（version {bver} → {hver}）")
        if bstat != hstat:
            changes.append(f"status {bstat} → {hstat}")
        if b.get("verification") != h.get("verification"):
            changes.append("verification 変更")
        if b.get("source") != h.get("source") or b.get("parent") != h.get("parent"):
            changes.append("source・parent 変更")
        if b.get("deprecated") != h.get("deprecated") and bstat == hstat == "deprecated":
            changes.append("deprecated 情報の変更")
        if changes:
            res.review.append(f"- `{rid}`（{hpath}）: " + "，".join(changes))
    for rid, (hpath, h) in sorted(head.items()):
        if rid not in base:
            res.review.append(f"- `{rid}`（{hpath}）: 追加（status {h.get('status')}，version {h.get('version')}）")
            if h.get("version") != 1:
                res.errors.append(f"B4 新しい要求ID '{rid}' の version は 1 から始める（現在 {h.get('version')}）")
    return res


# --------------------------------------------------------------------------- main


def run(root: Path, paths: list[str] | None, base_ref: str | None) -> tuple[int, Result]:
    rels = paths if paths else discover(root)
    if not rels and not base_ref:
        raise InputError(f"{REGISTRY_DIR}/ にレジストリ（*.yaml）がない")
    regs = load_registry_files(root, rels)
    res = check_standalone(root, regs)
    if base_ref:
        b = check_against_base(load_base(root, base_ref), regs)
        res.errors.extend(b.errors)
        res.review.extend(b.review)
    return (1 if res.errors else 0), res


def render_summary(res: Result, base_ref: str | None) -> str:
    lines = ["## 要求レジストリの検査（ADR-0012）", ""]
    lines.append(f"- 判定: {'不合格' if res.errors else '合格'}（エラー {len(res.errors)} 件）")
    if base_ref:
        lines.append(f"- 基準リビジョン: `{base_ref}`")
        lines.append("")
        lines.append("### 要レビュー（追加・変更・廃止された要求）")
        lines.append("")
        lines.extend(res.review or ["- なし"])
        if res.review:
            lines.append("")
            lines.append("レビュー担当は上の各要求について，本文・版・検証方法・影響先の妥当性を判定し，PRに記録する．")
    if res.errors:
        lines.append("")
        lines.append("### エラー")
        lines.append("")
        lines.extend(f"- {e}" for e in res.errors)
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("paths", nargs="*", help=f"検査するレジストリ（省略時は {REGISTRY_DIR}/*.yaml）．リポジトリルートからの相対パス")
    ap.add_argument("--root", type=Path, default=REPO_ROOT, help="リポジトリのルート")
    ap.add_argument("--base", help="比較する基準リビジョン（例: origin/develop，またはそのmerge-base）")
    ap.add_argument("--summary", type=Path, help="結果のMarkdownを追記するファイル（例: $GITHUB_STEP_SUMMARY）")
    args = ap.parse_args(argv)
    try:
        code, res = run(args.root.resolve(), args.paths, args.base)
    except InputError as exc:
        print(f"入力エラー: {exc}", file=sys.stderr)
        return 2
    text = render_summary(res, args.base)
    print(text, end="")
    if args.summary:
        with args.summary.open("a", encoding="utf-8") as f:
            f.write(text)
    return code


if __name__ == "__main__":
    sys.exit(main())
