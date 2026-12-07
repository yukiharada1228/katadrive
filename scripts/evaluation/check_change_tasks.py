#!/usr/bin/env python3
"""Mechanical checks for the change-task specifications (Issue E06-04).

Checks:
  1. Every task T1..T9 has exactly one requirement-diff file under
     docs/requirements/changes/ and is listed in docs/evaluation/change-tasks.md.
  2. Each diff file has the required metadata (category, base) and sections
     (requirement diff, acceptance criteria, golden-scenario necessity, bias forecast).
  3. Category/base in each file agree with the registered table in change-tasks.md.
  4. Evaluation tasks carry the restricted-access banner and their file name starts with "eval-".
  5. SHA-256 of every diff file matches the hash registry in change-tasks.md.
  6. Patches (states/events/guards/reasons/requirements tables and transition rows)
     are applied to lighting.md v1 / lighting-transitions.csv in a temp dir, and the
     result is checked with scripts/requirements/check_lighting_spec.py (coverage of the
     state x event product, guard completeness, FAULT command rule, etc.).
  7. New transition rows of task Tn use row IDs in T-n01..T-n99.
  8. Diff files contain no language-specific type names or code fragments
     (same forbidden patterns as check_lighting_spec.py).
  9. Pending-command liveness (lighting.md v1 section 5.3, LGT-005.6): in the patched
     transition table, a row of ACK_OK / ACK_FAIL / ACK_TIMEOUT that can fire while the
     event's command ID matches the pending command (it comes before the MATCHES_PENDING
     row of its pair and its guard is not COMMAND_ID_OUT_OF_RANGE) must either clear the
     pending command, or -- for ACK_OK / ACK_FAIL only -- have its reason code declared in a
     `<!-- deadline:keep-running: REASON[, ...] -->` marker, meaning the diff changes the
     deadline contract (section 7.4) so that the response deadline is not stopped and
     ACK_TIMEOUT still resolves the command.  ACK_TIMEOUT is generated once, so a
     non-resolving ACK_TIMEOUT row is always an error.

Exit codes: 0 = pass, 1 = fail, 2 = input error.  Standard library only.
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import io
import re
import sys
import tempfile
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "scripts" / "requirements"))
import check_lighting_spec as spec  # noqa: E402

CHANGES_DIR = REPO_ROOT / "docs" / "requirements" / "changes"
INDEX = REPO_ROOT / "docs" / "evaluation" / "change-tasks.md"
BASE_DOC = REPO_ROOT / "docs" / "requirements" / "lighting.md"
BASE_CSV = REPO_ROOT / "docs" / "requirements" / "lighting-transitions.csv"

BASE_DOC_SHA = "17eefa51e3ca65a3c8d1f793f0bc750fd44185372dbe5b28c78cf657b7f46d4f"
BASE_CSV_SHA = "7666a5ca47de69f0df0975ab55cb0ffa98ca47900a41db608481111a1edb90b1"

TASKS = [f"T{i}" for i in range(1, 10)]
CATEGORIES = {"開発用", "評価用", "M4以降"}
BASES = {"eval-base", "abi-base", "int-base"}
REQUIRED_SECTIONS = [
    "## 2. 要求差分",
    "## 3. 受入条件",
    "## 4. 追加ゴールデンシナリオの要否",
    "## 5. 偏りの事前予想",
]
# Identifiers that are allowed although they contain forbidden words:
# the base tag registered by the Issue and a key of the golden format (testdata/golden/README.md).
ALLOWED_TOKENS = ["int-base", "expect.state"]
BANNER = "**閲覧制限（`docs/evaluation/change-tasks.md` §4）．**"
TABLES = ["states", "events", "guards", "reasons", "requirements"]
OPS = ["add", "change", "delete"]


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def md_rows(block: str) -> list[list[str]]:
    rows = []
    for line in block.strip().splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if all(re.fullmatch(r":?-+:?", c) for c in cells):
            continue
        rows.append(cells)
    return rows[1:]


def marked(text: str, name: str) -> list[str]:
    return re.findall(rf"<!-- {re.escape(name)}:begin -->(.*?)<!-- {re.escape(name)}:end -->", text, re.S)


def meta(text: str, key: str) -> str | None:
    m = re.search(rf"^\| {re.escape(key)} \| (.+?) \|\s*$", text, re.M)
    return m.group(1) if m else None


def parse_index(text: str) -> dict[str, dict[str, str]]:
    blocks = marked(text, "tasks")
    if len(blocks) != 1:
        raise ValueError("change-tasks.md must have exactly one <!-- tasks --> table")
    out = {}
    for cells in md_rows(blocks[0]):
        # | ID | 内容 | 区分 | base | 要求差分 | 追加ゴールデン | ...
        tid = cells[0]
        out[tid] = {
            "category": cells[2],
            "base": cells[3].strip("`"),
            "file": cells[4].strip("`"),
            "golden": cells[5],
        }
    return out


def parse_hashes(text: str) -> dict[str, str]:
    blocks = marked(text, "hashes")
    if len(blocks) != 1:
        raise ValueError("change-tasks.md must have exactly one <!-- hashes --> table")
    return {c[0].strip("`"): c[1].strip("`") for c in md_rows(blocks[0])}


def apply_table_patches(doc: str, diff: str) -> str:
    for table in TABLES:
        m = re.search(rf"(<!-- {table}:begin -->)(.*?)(<!-- {table}:end -->)", doc, re.S)
        if not m:
            raise ValueError(f"lighting.md has no table marker '{table}'")
        lines = [ln for ln in m.group(2).strip().splitlines() if ln.strip().startswith("|")]
        header, rule = lines[0], lines[1]
        rows = md_rows(m.group(2))
        for op in OPS:
            for block in marked(diff, f"patch:{table}:{op}"):
                for cells in md_rows(block):
                    key = cells[0]
                    idx = [i for i, r in enumerate(rows) if r[0] == key]
                    if op == "add":
                        if idx:
                            raise ValueError(f"{table}: add of existing id {key}")
                        rows.append(cells)
                    elif not idx:
                        raise ValueError(f"{table}: {op} of unknown id {key}")
                    elif op == "change":
                        rows[idx[0]] = cells
                    else:
                        del rows[idx[0]]
        body = "\n".join([header, rule] + ["| " + " | ".join(r) + " |" for r in rows])
        doc = doc[: m.start(2)] + "\n" + body + "\n" + doc[m.end(2):]
    return doc


def apply_row_patches(csv_text: str, diff: str, task: str, errors: list[str]) -> str:
    rows = list(csv.reader(io.StringIO(csv_text)))
    header, body = rows[0], [r for r in rows[1:] if r]
    blocks = marked(diff, "patch:transitions")
    n = task[1:]
    for block in blocks:
        m = re.search(r"```csv\n(.*?)```", block, re.S)
        if not m:
            errors.append(f"{task}: transitions patch has no csv code block")
            continue
        prow = list(csv.reader(io.StringIO(m.group(1))))
        if prow[0] != ["op"] + header:
            errors.append(f"{task}: transitions patch header mismatch")
            continue
        for cells in prow[1:]:
            if not cells:
                continue
            op, rid, rest = cells[0], cells[1], cells[1:]
            idx = [i for i, r in enumerate(body) if r[0] == rid]
            if op == "add":
                if idx:
                    errors.append(f"{task}: add of existing row {rid}")
                    continue
                if not re.fullmatch(rf"T-{n}\d\d", rid) or rid.endswith("00"):
                    errors.append(f"{task}: new row {rid} is outside T-{n}01..T-{n}99")
                body.append(rest)
            elif not idx:
                errors.append(f"{task}: {op} of unknown row {rid}")
            elif op == "change":
                body[idx[0]] = rest
            elif op == "delete":
                del body[idx[0]]
            else:
                errors.append(f"{task}: unknown op {op}")
    # Keep rows of one (state, event) pair together and ordered by priority,
    # in order of the first appearance of each pair.
    first: dict[tuple[str, str], int] = {}
    for i, r in enumerate(body):
        first.setdefault((r[1], r[2]), i)
    body.sort(key=lambda r: (first[(r[1], r[2])], int(r[3]) if r[3].isdigit() else 0))
    out = io.StringIO()
    w = csv.writer(out, lineterminator="\n")
    w.writerow(header)
    w.writerows(body)
    return out.getvalue()


ACK_EVENTS = {"ACK_OK", "ACK_FAIL", "ACK_TIMEOUT"}
NON_MATCH_GUARDS = {"COMMAND_ID_OUT_OF_RANGE"}


def check_pending_liveness(csv_text: str, diff: str, where: str, errors: list[str]) -> None:
    rows = list(csv.DictReader(io.StringIO(csv_text)))
    declared = {
        r.strip()
        for line in re.findall(r"<!-- deadline:keep-running: (.+?) -->", diff)
        for r in line.split(",")
    }
    groups: dict[tuple[str, str], list[dict[str, str]]] = {}
    for r in rows:
        if r["event"] in ACK_EVENTS:
            groups.setdefault((r["state"], r["event"]), []).append(r)
    for (state, event), group in groups.items():
        group.sort(key=lambda r: int(r["priority"]) if r["priority"].isdigit() else 0)
        for r in group:
            if r["guard"] == "MATCHES_PENDING":
                break
            if r["guard"] in NON_MATCH_GUARDS or "保留中指令:=なし" in r["updates"]:
                continue
            rid = r["row_id"]
            if event == "ACK_TIMEOUT":
                errors.append(
                    f"{where}: {rid} ({state}, {event}) can match the pending command without "
                    "clearing it; ACK_TIMEOUT is generated once, so the command is never resolved (LGT-005.6)"
                )
            elif r["reason"] not in declared:
                errors.append(
                    f"{where}: {rid} ({state}, {event}) can match the pending command without "
                    f"clearing it, and reason {r['reason']} is not declared in a "
                    "'deadline:keep-running' marker; the response deadline would be stopped and "
                    "the command never resolved (LGT-005.6)"
                )


def has_patches(diff: str) -> bool:
    return bool(re.search(r"<!-- patch:", diff))


def check_task(task: str, path: Path, reg: dict[str, str], errors: list[str]) -> dict | None:
    text = path.read_text(encoding="utf-8")
    where = f"{task} ({path.name})"
    if meta(text, "タスクID") != task:
        errors.append(f"{where}: タスクID row is not {task}")
    cat = meta(text, "区分") or ""
    cat_word = next((c for c in CATEGORIES if cat.startswith(c)), None)
    if cat_word is None:
        errors.append(f"{where}: 区分 is not one of {sorted(CATEGORIES)}")
    elif cat_word != reg["category"]:
        errors.append(f"{where}: 区分 {cat_word} differs from change-tasks.md ({reg['category']})")
    base = meta(text, "base") or ""
    base_word = next((b for b in BASES if f"`{b}`" in base), None)
    if base_word is None:
        errors.append(f"{where}: base is not one of {sorted(BASES)}")
    elif base_word != reg["base"]:
        errors.append(f"{where}: base {base_word} differs from change-tasks.md ({reg['base']})")
    for sec in REQUIRED_SECTIONS:
        if sec not in text:
            errors.append(f"{where}: missing section '{sec}'")
    golden_sec = text.split("## 4. 追加ゴールデンシナリオの要否", 1)[-1]
    if not re.search(r"\*\*(要|不要|判断オラクルの追加シナリオは不要)[．。]", golden_sec[:200]):
        errors.append(f"{where}: golden necessity (要/不要) not stated at the top of section 4")
    is_eval = cat_word == "評価用"
    if is_eval != path.name.startswith("eval-"):
        errors.append(f"{where}: evaluation tasks (and only them) must be named eval-*.md")
    if is_eval and BANNER not in text:
        errors.append(f"{where}: evaluation task lacks the restricted-access banner")
    if BASE_DOC_SHA not in text:
        errors.append(f"{where}: base document hash of lighting.md v1 not cited")
    scrubbed = text
    for tok in ALLOWED_TOKENS:
        scrubbed = scrubbed.replace(tok, " " * len(tok))
    spec.check_forbidden(path.name, scrubbed, errors)

    if not has_patches(text):
        return None
    commands = re.findall(r"<!-- patch:commands: (.+?) -->", text)
    extra = [c.strip() for line in commands for c in line.split(",")]
    with tempfile.TemporaryDirectory() as tmp:
        doc = apply_table_patches(BASE_DOC.read_text(encoding="utf-8"), text)
        rows = apply_row_patches(BASE_CSV.read_text(encoding="utf-8"), text, task, errors)
        dpath, cpath = Path(tmp) / "lighting.md", Path(tmp) / "lighting-transitions.csv"
        dpath.write_text(doc, encoding="utf-8")
        cpath.write_text(rows, encoding="utf-8")
        check_pending_liveness(rows, text, where, errors)
        saved = spec.COMMAND_RE
        if extra:
            alts = "0|要求輝度|自動輝度|目標出力|" + "|".join(re.escape(e) for e in extra)
            spec.COMMAND_RE = re.compile(rf"^(NO_CHANGE|CMD\(({alts})\))$")
        try:
            # The forbidden-word scan of the patched doc repeats the base doc; skip it here.
            saved_fb = spec.check_forbidden
            spec.check_forbidden = lambda *a, **k: None
            errs, stats = spec.check(dpath, cpath)
        finally:
            spec.COMMAND_RE = saved
            spec.check_forbidden = saved_fb
    errors.extend(f"{where}: patched spec: {e}" for e in errs)
    return stats


def run(index_path: Path, changes_dir: Path) -> tuple[list[str], list[str]]:
    errors: list[str] = []
    report: list[str] = []
    if sha256(BASE_DOC) != BASE_DOC_SHA or sha256(BASE_CSV) != BASE_CSV_SHA:
        errors.append("lighting.md / lighting-transitions.csv differ from v1; diffs are relative to v1")
    index_text = index_path.read_text(encoding="utf-8")
    registry = parse_index(index_text)
    hashes = parse_hashes(index_text)
    if sorted(registry) != TASKS:
        errors.append(f"change-tasks.md tasks table must list exactly {TASKS}, got {sorted(registry)}")
    files = sorted(changes_dir.glob("*.md"))
    listed = {reg["file"] for reg in registry.values()}
    for f in files:
        rel = f.relative_to(REPO_ROOT).as_posix()
        if rel not in listed:
            errors.append(f"{rel}: not listed in change-tasks.md")
    for task in TASKS:
        reg = registry.get(task)
        if not reg:
            continue
        path = REPO_ROOT / reg["file"]
        if not path.is_file():
            errors.append(f"{task}: file {reg['file']} does not exist")
            continue
        actual = sha256(path)
        if hashes.get(reg["file"]) != actual:
            errors.append(f"{task}: SHA-256 mismatch for {reg['file']} (registered {hashes.get(reg['file'])}, actual {actual})")
        stats = check_task(task, path, reg, errors)
        line = f"{task} {reg['category']} {reg['base']} golden={reg['golden']} sha256={actual[:12]}"
        if stats:
            line += " patched: {states} states x {events} events = {pairs} pairs, covered {pairs_covered}, rows {rows}, requirements {requirements}".format(**stats)
        else:
            line += " (no table patch)"
        report.append(line)
    return errors, report


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--index", type=Path, default=INDEX)
    ap.add_argument("--changes-dir", type=Path, default=CHANGES_DIR)
    ap.add_argument("--print-hashes", action="store_true", help="print the hash registry rows and exit")
    args = ap.parse_args(argv)
    if args.print_hashes:
        for f in sorted(args.changes_dir.glob("*.md")):
            print(f"| `{f.relative_to(REPO_ROOT).as_posix()}` | `{sha256(f)}` |")
        return 0
    try:
        errors, report = run(args.index, args.changes_dir)
    except (OSError, ValueError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    for line in report:
        print(line)
    for e in errors:
        print(f"NG: {e}")
    if errors:
        print(f"FAIL: {len(errors)} error(s)")
        return 1
    print("PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
