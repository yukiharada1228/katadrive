#!/usr/bin/env python3
"""Compute size metrics of the lighting example (Issue E06-07).

Reads the frozen lighting specification and transition table and prints the
metrics recorded in docs/evaluation/example-representativeness.md section 2.
Uses only the standard library. Exit code 0 on success.

Usage:
    python3 scripts/evaluation/lighting_size_metrics.py [--json]
"""

from __future__ import annotations

import collections
import csv
import hashlib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SPEC = ROOT / "docs" / "requirements" / "lighting.md"
TABLE = ROOT / "docs" / "requirements" / "lighting-transitions.csv"


def _block(text: str, name: str) -> str:
    begin = f"<!-- {name}:begin -->"
    end = f"<!-- {name}:end -->"
    return text.split(begin, 1)[1].split(end, 1)[0]


def _table_ids(block: str) -> list[str]:
    ids = []
    for line in block.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if not cells or not cells[0] or cells[0].startswith("---"):
            continue
        ids.append(cells[0])
    # first row is the header
    return ids[1:]


def _section(text: str, heading: str) -> str:
    start = text.index(heading)
    rest = text[start + len(heading):]
    nxt = re.search(r"^### |^## ", rest, re.M)
    return rest[: nxt.start()] if nxt else rest


def compute() -> dict:
    spec = SPEC.read_text(encoding="utf-8")
    with TABLE.open(encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))

    pairs = collections.Counter((r["state"], r["event"]) for r in rows)
    mode_edges = sorted(
        {(r["state"], r["next_state"]) for r in rows if r["state"] != r["next_state"]}
    )
    derived = _table_ids(_block(spec, "requirements"))
    contracts = re.findall(r"^### 7\.\d+ ", spec, re.M)
    # section 3: the first table lists bounded contexts, the second lists invariant owners
    sec3 = _section(spec, "## 3. ")
    first_table = sec3.split("不変条件の所有者")[0]
    contexts = [
        line
        for line in first_table.splitlines()
        if line.startswith("| ") and not line.startswith("| コンテキスト")
    ]
    owners = [
        line
        for line in sec3.split("不変条件の所有者")[1].splitlines()
        if line.startswith("| ") and not line.startswith("| 不変条件")
    ]
    deadlines = [
        line
        for line in _section(spec, "### 5.4 ").splitlines()
        if line.startswith("| ") and not line.startswith("| 名称")
    ]
    return {
        "inputs": {
            "spec": str(SPEC.relative_to(ROOT)),
            "spec_sha256": hashlib.sha256(SPEC.read_bytes()).hexdigest(),
            "table": str(TABLE.relative_to(ROOT)),
            "table_sha256": hashlib.sha256(TABLE.read_bytes()).hexdigest(),
        },
        "mode_kinds": len(_table_ids(_block(spec, "states"))),
        "state_variables": len(
            [
                line
                for line in _section(spec, "## 4. ").split("要求モードの種類（遷移表の状態ID）")[0].splitlines()
                if line.startswith("| ") and not line.startswith("| 変数")
            ]
        ),
        "event_kinds": len(_table_ids(_block(spec, "events"))),
        "guard_kinds": len(_table_ids(_block(spec, "guards"))),
        "reason_codes": len(_table_ids(_block(spec, "reasons"))),
        "decision_kinds": len(collections.Counter(r["decision"] for r in rows)),
        "state_event_pairs": len(pairs),
        "pairs_with_multiple_rows": sum(1 for v in pairs.values() if v > 1),
        "transition_rows": len(rows),
        "rows_by_decision": dict(sorted(collections.Counter(r["decision"] for r in rows).items())),
        "rows_changing_mode": sum(r["state"] != r["next_state"] for r in rows),
        "distinct_mode_edges": len(mode_edges),
        "mode_edges": [f"{a}->{b}" for a, b in mode_edges],
        "rows_with_command": sum(r["command"].startswith("CMD") for r in rows),
        "rows_with_updates": sum(r["updates"] != "-" for r in rows),
        "parent_requirements": len({i.split(".")[0] for i in derived}),
        "derived_requirements": len(derived),
        "external_contracts": len(contracts),
        "bounded_contexts": len(contexts),
        "invariant_owners_rows": len(owners),
        "deadlines": len(deadlines),
    }


def main(argv: list[str]) -> int:
    metrics = compute()
    if "--json" in argv:
        print(json.dumps(metrics, ensure_ascii=False, indent=2))
        return 0
    for key, value in metrics.items():
        print(f"{key}: {value}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
