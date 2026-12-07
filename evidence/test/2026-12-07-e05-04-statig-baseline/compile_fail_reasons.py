#!/usr/bin/env python3
"""Check that each compile_fail doctest of baseline D fails for the intended
reason (Issue E05-04). A compile_fail doctest passes on any compile error, so
the same lines are compiled here one by one and the error codes recorded.

Copies benchmarks/statig to benchmarks/.cfcheck (removed at the end).
Exit 0 if every line fails with the expected error code.
"""

from __future__ import annotations

import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
SRC = ROOT / "benchmarks" / "statig"
WORK = ROOT / "benchmarks" / ".cfcheck"

CASES = [
    ("LGT-001.2 FAULT without reason", "let _ = lighting_statig::machine::State::Fault {};", "E0063"),
    ("LGT-005.5 CommandId without check", "let _ = lighting_statig::CommandId(core::num::NonZeroU16::MIN);", "E0423"),
    ("LGT-002.1 SET with raw integer",
     "let _ = lighting_statig::Command::Set { id: lighting_statig::CommandId::FIRST, brightness: 50 };", "E0308"),
    ("LGT-002 Brightness without check", "let _ = lighting_statig::Brightness(200);", "E0423"),
    ("control: valid construction compiles",
     "let _ = lighting_statig::machine::State::Fault { reason: lighting_statig::FaultReason::ActuatorFailed };", None),
]


def main() -> int:
    env = dict(os.environ, CARGO_TARGET_DIR=str(ROOT / "target" / "cfcheck-build"))
    ok = True
    try:
        if WORK.exists():
            shutil.rmtree(WORK)
        shutil.copytree(SRC, WORK, ignore=shutil.ignore_patterns("target"))
        (WORK / "examples").mkdir()
        for name, line, expected in CASES:
            (WORK / "examples" / "cf.rs").write_text(f"fn main() {{\n    {line}\n}}\n", encoding="utf-8")
            r = subprocess.run(["cargo", "build", "--locked", "--example", "cf"], cwd=WORK, env=env,
                               text=True, capture_output=True, check=False)
            codes = sorted(set(re.findall(r"error\[(E\d{4})\]", r.stderr)))
            if expected is None:
                good = r.returncode == 0
            else:
                good = r.returncode != 0 and codes == [expected]
            ok &= good
            print(f"{'ok  ' if good else 'FAIL'} {name}: exit {r.returncode}, errors {codes or 'none'}, expected {expected or 'compiles'}")
    finally:
        if WORK.exists():
            shutil.rmtree(WORK)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
