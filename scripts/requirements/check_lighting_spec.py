#!/usr/bin/env python3
"""照明例題の要求仕様と遷移表の機械検査（Issue E06-01）．

検査内容:
  1. 遷移表に全状態×全イベントの組が1行以上ある（状態・イベントは仕様書の表から抽出）
  2. 各組の priority が1からの連番で，条件が完結している
     （1行なら ALWAYS，複数行なら最後だけ OTHERWISE，途中に ALWAYS/OTHERWISE がない）
  3. 列の値（条件・判断種別・次状態・理由コード・要求ID・指令）が仕様書で定義済み
  4. ERROR・REJECTED・IGNORED の行は状態を変えず，指令を出さない．
     FAULT の行で指令（CMD）を持つのは REQ_OFF の行のみ
  5. 理由コードと判断種別の組が仕様書の理由コード表と一致する
  6. 仕様書の各要求IDに検証方法があり，ID が重複しない．LGT-001〜005 は遷移表から参照される
  7. 仕様書と遷移表に Rust・C のコード片や言語固有の型名が含まれない

終了コード: 0 = 合格，1 = 不合格，2 = 入力ファイルの読み込み失敗．
標準ライブラリのみを使う．
"""

from __future__ import annotations

import argparse
import csv
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
DEFAULT_DOC = REPO_ROOT / "docs" / "requirements" / "lighting.md"
DEFAULT_CSV = REPO_ROOT / "docs" / "requirements" / "lighting-transitions.csv"

COLUMNS = [
    "row_id", "state", "event", "priority", "guard", "decision",
    "next_state", "updates", "command", "reason", "requirements",
]
DECISIONS = {"ACCEPTED", "SAFE_SIDE", "REJECTED", "IGNORED", "ERROR"}
NON_MUTATING = {"REJECTED", "IGNORED", "ERROR"}
COMMAND_RE = re.compile(r"^(NO_CHANGE|CMD\((0|要求輝度|自動輝度|目標出力)\))$")
# FAULT 中に指令（CMD）を持ってよいイベント．再消灯は明示的な要求でのみ行う（LGT-003.4）．
FAULT_COMMAND_EVENTS = {"REQ_OFF"}
ROW_ID_RE = re.compile(r"^T-\d{3}$")
REQ_ID_RE = re.compile(r"^(LGT-\d{3}|DDD-\d{2})\.\d+$")
TRACED_PARENTS = ["LGT-001", "LGT-002", "LGT-003", "LGT-004", "LGT-005"]

# 言語固有の型名・キーワード・コード片（大文字小文字を区別し，ASCII の語境界で照合する）．
# 語境界は ASCII の英数字と '_' のみで判定する．和文字に隣接していても検出する（例:「NULLを返す」）．
_B = r"(?<![A-Za-z0-9_])"
_E = r"(?![A-Za-z0-9_])"
FORBIDDEN_PATTERNS = [
    (_B + r"(u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64)" + _E, "Rust の数値型名"),
    (_B + r"(u?int(8|16|32|64)_t|size_t|uintptr_t|bool|char|int|float|double|long|short|const|static"
     r"|unsigned|signed|typedef|struct|union|enum|void)" + _E, "C の型名・キーワード"),
    (_B + r"(Option|Result|Some|None|Ok|Err|Vec|Box|String|str|Self|TryFrom|From|Into|impl|fn|pub|let|mut"
     r"|match|trait|unsafe|extern|crate|mod|unwrap|expect|panic)" + _E, "Rust の型名・キーワード"),
    (r"repr\(C\)|#\[|#include|::|(?<!-)->|&mut|" + _B + r"(NULL|nullptr)" + _E, "コード片の記法"),
    (r"```\s*(rust|rs|c|cpp|c\+\+|h)" + _E, "Rust・C のコードブロック"),
]


def parse_marked_table(text: str, name: str) -> list[list[str]]:
    """<!-- name:begin --> と <!-- name:end --> の間の Markdown 表を行のリストとして返す．"""
    m = re.search(rf"<!-- {name}:begin -->(.*?)<!-- {name}:end -->", text, re.S)
    if not m:
        raise ValueError(f"仕様書に表マーカー '{name}' がない")
    rows = []
    for line in m.group(1).strip().splitlines():
        line = line.strip()
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip("|").split("|")]
        if all(re.fullmatch(r":?-+:?", c) for c in cells):
            continue
        rows.append(cells)
    return rows[1:]  # 見出し行を除く


def check_forbidden(label: str, text: str, errors: list[str]) -> None:
    for lineno, line in enumerate(text.splitlines(), 1):
        for pattern, kind in FORBIDDEN_PATTERNS:
            for m in re.finditer(pattern, line):
                errors.append(f"{label}:{lineno}: {kind}「{m.group(0)}」が含まれる")


def check(doc_path: Path, csv_path: Path) -> tuple[list[str], dict]:
    errors: list[str] = []
    doc = doc_path.read_text(encoding="utf-8")
    csv_text = csv_path.read_text(encoding="utf-8")

    states = [r[0] for r in parse_marked_table(doc, "states")]
    events = [r[0] for r in parse_marked_table(doc, "events")]
    guards = {r[0] for r in parse_marked_table(doc, "guards")}
    reasons = {r[0]: r[1] for r in parse_marked_table(doc, "reasons")}
    req_rows = parse_marked_table(doc, "requirements")

    # 要求ID と検証方法
    req_ids: list[str] = []
    for cells in req_rows:
        if len(cells) < 3:
            errors.append(f"要求表の列数が不足: {cells}")
            continue
        rid, text, method = cells[0], cells[1], cells[2]
        if not REQ_ID_RE.match(rid):
            errors.append(f"要求ID '{rid}' が安定IDの形式（親ID.枝番）でない")
        if not text:
            errors.append(f"要求ID '{rid}' の要求文が空")
        if not method:
            errors.append(f"要求ID '{rid}' に検証方法がない")
        req_ids.append(rid)
    for rid in sorted({r for r in req_ids if req_ids.count(r) > 1}):
        errors.append(f"要求ID '{rid}' が重複している")
    req_set = set(req_ids)

    for name, values in (("状態", states), ("イベント", events)):
        if not values:
            errors.append(f"仕様書から{name}の一覧を取得できない")
        for v in sorted({x for x in values if values.count(x) > 1}):
            errors.append(f"{name}ID '{v}' が重複している")

    # 遷移表
    reader = csv.reader(csv_text.splitlines())
    header = next(reader, None)
    if header != COLUMNS:
        errors.append(f"遷移表の列が想定と異なる: {header}")
        return errors, {}
    rows = []
    for lineno, cells in enumerate(reader, 2):
        if not cells:
            continue
        if len(cells) != len(COLUMNS):
            errors.append(f"遷移表 {lineno}行目: 列数 {len(cells)} が {len(COLUMNS)} でない")
            continue
        rows.append((lineno, dict(zip(COLUMNS, cells))))

    seen_ids: set[str] = set()
    groups: dict[tuple[str, str], list[tuple[int, dict]]] = {}
    traced: set[str] = set()
    for lineno, r in rows:
        where = f"遷移表 {lineno}行目（{r['row_id']}）"
        if not ROW_ID_RE.match(r["row_id"]):
            errors.append(f"{where}: row_id の形式が不正")
        if r["row_id"] in seen_ids:
            errors.append(f"{where}: row_id が重複している")
        seen_ids.add(r["row_id"])
        if r["state"] not in states:
            errors.append(f"{where}: 未定義の状態 '{r['state']}'")
        if r["event"] not in events:
            errors.append(f"{where}: 未定義のイベント '{r['event']}'")
        if r["guard"] not in guards:
            errors.append(f"{where}: 未定義の条件 '{r['guard']}'")
        if r["decision"] not in DECISIONS:
            errors.append(f"{where}: 未定義の判断種別 '{r['decision']}'")
        if r["next_state"] not in states:
            errors.append(f"{where}: 未定義の次状態 '{r['next_state']}'")
        if not COMMAND_RE.match(r["command"]):
            errors.append(f"{where}: 指令 '{r['command']}' が NO_CHANGE / CMD(t) の形式でない")
        if r["reason"] not in reasons:
            errors.append(f"{where}: 未定義の理由コード '{r['reason']}'")
        elif reasons[r["reason"]] != r["decision"]:
            errors.append(
                f"{where}: 理由コード '{r['reason']}' の判断種別は {reasons[r['reason']]} だが行は {r['decision']}"
            )
        if not r["updates"]:
            errors.append(f"{where}: updates が空（更新なしは '-' と書く）")
        reqs = [x for x in r["requirements"].split(";") if x]
        if not reqs:
            errors.append(f"{where}: 要求IDがない")
        for x in reqs:
            if x not in req_set:
                errors.append(f"{where}: 仕様書にない要求ID '{x}'")
            traced.add(x.split(".")[0])
        if r["decision"] in NON_MUTATING:
            if r["next_state"] != r["state"] or r["updates"] != "-" or r["command"] != "NO_CHANGE":
                errors.append(f"{where}: {r['decision']} の行は状態・指令を変えてはならない")
        if r["state"] == "FAULT" and r["command"] != "NO_CHANGE" and r["event"] not in FAULT_COMMAND_EVENTS:
            errors.append(f"{where}: FAULT 中に指令を出せるのは REQ_OFF のみ（自動の再消灯は禁止）")
        try:
            prio = int(r["priority"])
        except ValueError:
            errors.append(f"{where}: priority '{r['priority']}' が整数でない")
            prio = -1
        groups.setdefault((r["state"], r["event"]), []).append((prio, r))

    # 直積の網羅と条件の完結性
    missing = [(s, e) for s in states for e in events if (s, e) not in groups]
    for s, e in missing:
        errors.append(f"遷移表に組（{s}, {e}）がない")
    for (s, e), items in groups.items():
        prios = [p for p, _ in items]
        if prios != list(range(1, len(items) + 1)):
            errors.append(f"組（{s}, {e}）の priority が1からの連番でない: {prios}")
        ordered = [r for _, r in sorted(items, key=lambda x: x[0])]
        gs = [r["guard"] for r in ordered]
        if len(gs) == 1:
            if gs[0] != "ALWAYS":
                errors.append(f"組（{s}, {e}）は1行だが条件が ALWAYS でない: {gs[0]}")
        else:
            if gs[-1] != "OTHERWISE":
                errors.append(f"組（{s}, {e}）の最後の行の条件が OTHERWISE でない: {gs[-1]}")
            if any(g in ("ALWAYS", "OTHERWISE") for g in gs[:-1]):
                errors.append(f"組（{s}, {e}）の途中の行に ALWAYS/OTHERWISE がある: {gs}")
            if len(set(gs)) != len(gs):
                errors.append(f"組（{s}, {e}）に同じ条件が重複している: {gs}")

    for parent in TRACED_PARENTS:
        if parent not in traced:
            errors.append(f"要求 {parent} を参照する遷移表の行がない")

    check_forbidden(str(doc_path.name), doc, errors)
    check_forbidden(str(csv_path.name), csv_text, errors)

    stats = {
        "states": len(states),
        "events": len(events),
        "pairs": len(states) * len(events),
        "pairs_covered": len(states) * len(events) - len(missing),
        "rows": len(rows),
        "requirements": len(req_ids),
    }
    return errors, stats


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--doc", type=Path, default=DEFAULT_DOC)
    ap.add_argument("--csv", type=Path, default=DEFAULT_CSV)
    args = ap.parse_args(argv)
    try:
        errors, stats = check(args.doc, args.csv)
    except (OSError, ValueError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    for e in errors:
        print(f"NG: {e}")
    if stats:
        print(
            "状態 {states} × イベント {events} = {pairs} 組，網羅 {pairs_covered} 組，"
            "遷移表 {rows} 行，要求 {requirements} 件".format(**stats)
        )
    if errors:
        print(f"不合格: {len(errors)} 件")
        return 1
    print("合格")
    return 0


if __name__ == "__main__":
    sys.exit(main())
