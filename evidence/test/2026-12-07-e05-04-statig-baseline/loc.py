#!/usr/bin/env python3
"""Line counts of baseline D (Issue E05-04; README §8).

Counts, per Rust file under benchmarks/statig/src and tests: total lines,
blank lines, comment lines (stripped line starts with `//`, including doc
comments) and code lines (the rest). A plain line count, not a complexity
measure.
"""

from __future__ import annotations

from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BASE = ROOT / "benchmarks" / "statig"


def main() -> None:
    files = sorted(BASE.glob("src/**/*.rs")) + sorted(BASE.glob("tests/**/*.rs"))
    print("file\ttotal\tblank\tcomment\tcode")
    sums = {"src": 0, "tests": 0}
    for p in files:
        lines = p.read_text(encoding="utf-8").splitlines()
        blank = sum(1 for line in lines if not line.strip())
        comment = sum(1 for line in lines if line.strip().startswith("//"))
        code = len(lines) - blank - comment
        rel = p.relative_to(ROOT).as_posix()
        sums["tests" if "/tests/" in rel else "src"] += code
        print(f"{rel}\t{len(lines)}\t{blank}\t{comment}\t{code}")
    print(f"total code lines: src {sums['src']}, tests {sums['tests']}")


if __name__ == "__main__":
    main()
