#!/usr/bin/env python3
"""Compare a transition table (CSV) with generated state diagrams (E13-02).

Independent oracle for requirement GEN-01: the transition table is read with
Python's csv module and the generated Mermaid and DOT files are parsed back
into edge sets. Each edge is (row_id, state, event, guard, next_state). The
edge set of every diagram must equal the edge set of the table: every row is
drawn exactly once, nothing else is drawn, and nothing is drawn as unknown.

The parsers accept only the subset of Mermaid / DOT that the state-diagram
generator writes (docs/architecture/state-diagram.md §5); anything else in an
arrow line is reported as an error instead of being skipped.

Usage:
  compare_state_diagram.py --table docs/requirements/lighting-transitions.csv \
      --mermaid generated/lighting/state-diagram/lighting.mmd \
      --dot generated/lighting/state-diagram/lighting.dot

Exit codes: 0 = sets equal, 1 = difference, 2 = usage or parse error.
"""
from __future__ import annotations

import argparse
import csv
import re
import sys

Edge = tuple[str, str, str, str, str]

LABEL = re.compile(r"^(\S+) (\S+) \[([^\]]+)\](.*)$")
MMD_STATE = re.compile(r'^state "([^"]+)" as (\w+)$')
MMD_ARROW = re.compile(r"^(\w+) --> (\w+) : (.+)$")
DOT_NODE = re.compile(r'^(\w+) \[label="([^"]+)"(?:, style=dashed)?\];$')
DOT_EDGE = re.compile(r'^(\w+) -> (\w+) \[label="([^"]+)"(?:, style=dashed)?\];$')


class ParseError(Exception):
    pass


def read_table(path: str) -> set[Edge]:
    with open(path, newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    need = {"row_id", "state", "event", "guard", "next_state"}
    if not rows or not need <= set(rows[0]):
        raise ParseError(f"{path}: columns {sorted(need)} required")
    out = set()
    for r in rows:
        e = (r["row_id"], r["state"], r["event"], r["guard"], r["next_state"])
        if e in out:
            raise ParseError(f"{path}: duplicate row {e}")
        out.add(e)
    return out


def edge_of(label: str, src: str, dst: str, where: str) -> Edge:
    m = LABEL.match(label)
    if not m:
        raise ParseError(f"{where}: label {label!r} is not 'row event [guard]'")
    row, event, guard, rest = m.groups()
    # Anything after the guard is an unknown mark ('? ...'); keep it visible
    # in the compared value so that an unknown transition never matches.
    if rest:
        guard = guard + rest
    return (row, src, event, guard, dst)


def body_lines(path: str, comment: str) -> list[str]:
    with open(path, encoding="utf-8") as f:
        lines = [ln.strip() for ln in f.read().split("\n")]
    return [ln for ln in lines if ln and not ln.startswith(comment)]


def read_mermaid(path: str) -> list[Edge]:
    lines = body_lines(path, "%%")
    if not lines or lines[0] != "stateDiagram-v2":
        raise ParseError(f"{path}: first statement is not stateDiagram-v2")
    names: dict[str, str] = {}
    edges: list[Edge] = []
    for ln in lines[1:]:
        if m := MMD_STATE.match(ln):
            names[m.group(2)] = m.group(1)
        elif m := MMD_ARROW.match(ln):
            src, dst, labels = m.groups()
            for lab in labels.split("<br/>"):
                edges.append(edge_of(lab, names[src], names[dst], path))
        elif ln.startswith("classDef ") or ln.startswith("class "):
            continue
        else:
            raise ParseError(f"{path}: unexpected line {ln!r}")
    return edges


def read_dot(path: str) -> list[Edge]:
    lines = body_lines(path, "//")
    if not lines or not re.match(r'^digraph "[\w-]+" \{$', lines[0]) or lines[-1] != "}":
        raise ParseError(f"{path}: not a digraph block")
    names: dict[str, str] = {}
    edges: list[Edge] = []
    for ln in lines[1:-1]:
        if ln.startswith("node ["):
            continue
        if m := DOT_EDGE.match(ln):
            src, dst, label = m.groups()
            edges.append(edge_of(label, names[src], names[dst], path))
        elif m := DOT_NODE.match(ln):
            names[m.group(1)] = m.group(2)
        else:
            raise ParseError(f"{path}: unexpected line {ln!r}")
    return edges


def compare(name: str, table: set[Edge], drawn: list[Edge]) -> int:
    drawn_set = set(drawn)
    problems = 0
    if len(drawn) != len(drawn_set):
        print(f"FAIL {name}: {len(drawn) - len(drawn_set)} transition(s) drawn twice")
        problems += 1
    for e in sorted(table - drawn_set):
        print(f"FAIL {name}: missing {e}")
        problems += 1
    for e in sorted(drawn_set - table):
        print(f"FAIL {name}: not in the table {e}")
        problems += 1
    if problems == 0:
        print(f"ok   {name}: {len(drawn_set)} transitions equal the table")
    return problems


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--table", required=True)
    ap.add_argument("--mermaid", action="append", default=[])
    ap.add_argument("--dot", action="append", default=[])
    a = ap.parse_args()
    if not a.mermaid and not a.dot:
        ap.error("give at least one --mermaid or --dot")
    try:
        table = read_table(a.table)
        problems = 0
        for p in a.mermaid:
            problems += compare(p, table, read_mermaid(p))
        for p in a.dot:
            problems += compare(p, table, read_dot(p))
    except (ParseError, KeyError, OSError) as e:
        print(f"ERROR: {e}", file=sys.stderr)
        return 2
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
