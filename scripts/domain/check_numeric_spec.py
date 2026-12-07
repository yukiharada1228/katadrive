#!/usr/bin/env python3
"""Check that every arithmetic operation of the core is classified (E07-03).

Requirement IDs: CORE-05, LGT-002. Specification: docs/domain/numeric-spec.md.

The core crates (kd-lighting-domain and kd-lighting-app) reject unchecked
integer operators and `as` casts with Clippy lints (numeric-spec.md section 5).
What remains are method calls and conversions that the lints accept. This
script makes sure each of them is listed in the operation table of
numeric-spec.md with an overflow policy:

1. Every arithmetic method call (`checked_*`, `saturating_*`, ...), every
   checked integer narrowing (`u8::try_from(...)` etc.) and every
   `#[expect(clippy::<numeric lint>)]` in `src/` carries a `NUM-xx` tag on
   the same line or in the comment lines directly above it.
2. The tag is a row of the table, and the kind of the call matches the
   policy of the row (checked_* / try_from -> checked, saturating_* ->
   saturating, #[expect] -> range-proof).
3. Wrapping and unchecked operations (`wrapping_*`, `overflowing_*`,
   `unchecked_*`, `Wrapping<..>`) do not appear at all: the specification
   forbids implicit wrap (lighting.md section 5.2).
4. Every row names a source file that contains its tag, and every boundary
   test named in the row exists as a `fn` in the tests of that crate.

Usage: python3 scripts/domain/check_numeric_spec.py [--root DIR]
Exit status: 0 when every check passes, 1 otherwise.
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

CRATES = ("examples/cabin-lighting/domain", "examples/cabin-lighting/app")
SPEC = "docs/domain/numeric-spec.md"
POLICIES = ("checked", "saturating", "range-proof", "comparison")

TAG = re.compile(r"\bNUM-\d{2}\b")
ARITH_METHOD = re.compile(r"\.(checked|saturating|wrapping|overflowing|unchecked|strict)_\w+\s*\(")
NARROWING = re.compile(r"\b(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize)::try_from\s*\(")
NUMERIC_EXPECT = re.compile(
    r"#\[expect\([^\]]*clippy::(arithmetic_side_effects|integer_division|as_conversions|cast_\w+|float_arithmetic)"
)
FORBIDDEN = re.compile(r"\.(wrapping|overflowing|unchecked)_\w+\s*\(|\bWrapping\s*<|\bcore::num::Wrapping\b")
ROW = re.compile(r"^\|\s*(NUM-\d{2})\s*\|(.*)\|\s*$")
BACKTICK = re.compile(r"`([^`]+)`")


@dataclass
class Row:
    num: str
    location: list[str]
    policy: str
    tests: list[str]


@dataclass
class Site:
    path: str
    line: int
    kind: str  # checked | saturating | range-proof | forbidden
    text: str
    tags: list[str] = field(default_factory=list)


def parse_rows(spec: str) -> tuple[dict[str, Row], list[str]]:
    """Rows of the operation table: | ID | 演算 | 場所 | 型・単位 | 方針 | 失敗 | 丸め | 境界値テスト |."""
    rows: dict[str, Row] = {}
    errors: list[str] = []
    for n, line in enumerate(spec.splitlines(), 1):
        m = ROW.match(line.strip())
        if not m:
            continue
        cells = [c.strip() for c in m.group(2).split("|")]
        if len(cells) != 7:
            errors.append(f"{SPEC}:{n}: {m.group(1)} has {len(cells) + 1} columns, expected 8")
            continue
        _op, location, _unit, policy, _fail, _rounding, tests = cells
        policy = policy.strip("`")
        if policy not in POLICIES:
            errors.append(f"{SPEC}:{n}: {m.group(1)} has policy {policy!r}, expected one of {POLICIES}")
        if m.group(1) in rows:
            errors.append(f"{SPEC}:{n}: duplicate row {m.group(1)}")
        rows[m.group(1)] = Row(
            num=m.group(1),
            location=[p for p in BACKTICK.findall(location) if p.endswith(".rs")],
            policy=policy,
            tests=[t for t in BACKTICK.findall(tests) if re.fullmatch(r"[a-z_0-9]+", t)],
        )
    if not rows:
        errors.append(f"{SPEC}: no NUM-xx rows found")
    return rows, errors


def is_comment(line: str) -> bool:
    return line.lstrip().startswith("//")


def code_part(line: str) -> str:
    """The line without a trailing `//` comment (string literals are not used in src/)."""
    return "" if is_comment(line) else line.split("//", 1)[0]


def find_sites(path: str, text: str) -> list[Site]:
    lines = text.splitlines()
    sites: list[Site] = []
    for i, line in enumerate(lines):
        code = code_part(line)
        found: list[str] = []
        for m in ARITH_METHOD.finditer(code):
            kind = m.group(1)
            found.append("checked" if kind in ("checked", "strict") else kind)
        for _ in NARROWING.finditer(code):
            found.append("checked")
        if NUMERIC_EXPECT.search(code):
            found.append("range-proof")
        if FORBIDDEN.search(code):
            found.append("forbidden")
        if not found:
            continue
        tags = TAG.findall(line)
        j = i - 1
        while j >= 0 and is_comment(lines[j]):
            tags += TAG.findall(lines[j])
            j -= 1
        for kind in found:
            kind = {"wrapping": "forbidden", "overflowing": "forbidden", "unchecked": "forbidden"}.get(kind, kind)
            sites.append(Site(path, i + 1, kind, line.strip(), tags))
    return sites


def check(root: Path) -> tuple[list[str], list[str]]:
    errors: list[str] = []
    notes: list[str] = []
    spec_path = root / SPEC
    if not spec_path.is_file():
        return [f"{SPEC}: missing"], notes
    rows, errs = parse_rows(spec_path.read_text(encoding="utf-8"))
    errors += errs

    tags_by_file: dict[str, set[str]] = {}
    test_fns_by_crate: dict[str, set[str]] = {}
    all_sites: list[Site] = []
    for crate in CRATES:
        src = root / crate / "src"
        if not src.is_dir():
            errors.append(f"{crate}/src: missing")
            continue
        for f in sorted(src.rglob("*.rs")):
            rel = f.relative_to(root).as_posix()
            text = f.read_text(encoding="utf-8")
            tags_by_file[rel] = set(TAG.findall(text))
            all_sites += find_sites(rel, text)
        fns: set[str] = set()
        tests = root / crate / "tests"
        if tests.is_dir():
            for f in tests.glob("*.rs"):
                fns |= set(re.findall(r"\bfn\s+([a-z_0-9]+)\s*\(", f.read_text(encoding="utf-8")))
        test_fns_by_crate[crate] = fns

    for s in all_sites:
        where = f"{s.path}:{s.line}"
        if s.kind == "forbidden":
            errors.append(f"{where}: wrapping/unchecked operation is forbidden (numeric-spec.md §2): {s.text}")
            continue
        if not s.tags:
            errors.append(f"{where}: {s.kind} operation without a NUM-xx tag: {s.text}")
            continue
        for t in s.tags:
            row = rows.get(t)
            if row is None:
                errors.append(f"{where}: tag {t} is not a row of {SPEC}")
            elif row.policy != s.kind:
                errors.append(f"{where}: {s.kind} operation tagged {t}, whose policy is {row.policy}")

    for path, tags in tags_by_file.items():
        for t in sorted(tags):
            if t not in rows:
                errors.append(f"{path}: mentions {t}, which is not a row of {SPEC}")

    for num, row in sorted(rows.items()):
        if not row.location:
            errors.append(f"{SPEC}: {num} names no source file")
        for loc in row.location:
            if loc not in tags_by_file:
                errors.append(f"{SPEC}: {num} names {loc}, which is not a source file of the core crates")
            elif num not in tags_by_file[loc]:
                errors.append(f"{SPEC}: {num} names {loc}, but the file has no {num} tag")
        if not row.tests:
            errors.append(f"{SPEC}: {num} names no boundary test")
        crate = next((c for c in CRATES if any(loc.startswith(c + "/") for loc in row.location)), None)
        for t in row.tests:
            if crate is None or t not in test_fns_by_crate.get(crate, set()):
                errors.append(f"{SPEC}: {num} names test {t}, which is not a test fn of {crate}")

    counts: dict[str, int] = {}
    for s in all_sites:
        counts[s.kind] = counts.get(s.kind, 0) + 1
    notes.append(f"rows: {len(rows)} ({', '.join(f'{p}={sum(r.policy == p for r in rows.values())}' for p in POLICIES)})")
    notes.append(f"sites in src/: {len(all_sites)} ({', '.join(f'{k}={v}' for k, v in sorted(counts.items()))})")
    return errors, notes


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    args = ap.parse_args(argv)
    errors, notes = check(args.root)
    for n in notes:
        print(n)
    for e in errors:
        print(f"ERROR: {e}", file=sys.stderr)
    print("numeric spec: " + ("passed" if not errors else f"failed ({len(errors)} errors)"))
    return 0 if not errors else 1


if __name__ == "__main__":
    sys.exit(main())
