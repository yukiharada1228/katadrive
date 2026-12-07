#!/usr/bin/env python3
"""Deliberate-defect (mutant) check of baseline D (Issue E05-04).

Copies benchmarks/statig to benchmarks/.mutant (same directory depth, so the
tests' include_str! of the transition table still resolves; removed at the
end), applies one textual mutation at a time, and runs

  * cargo test --no-fail-fast --locked        (expected: exit != 0)
  * kd-harness run over testdata/golden       (recorded; may or may not fail)

Prints one line per mutant and writes logs/mutant-<id>.log. Exit 0 only if
every mutant is detected by the unit/boundary/table/property tests.
Run from the repository root after `cargo build -p kd-harness --locked --bins`.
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
WORK = ROOT / "benchmarks" / ".mutant"
LOGS = Path(__file__).resolve().parent / "logs"

# (id, file, original text, mutated text, description)
MUTANTS = [
    ("m1", "src/machine.rs",
     "if self.pending.is_none() && self.confirmed_output == Some(Brightness::OFF) {",
     "if self.confirmed_output == Some(Brightness::OFF) {",
     "recovery condition ignores the pending command (T-068/T-069)"),
    ("m2", "src/machine.rs",
     "                self.last_lux = None;\n                Reason::InputTimeoutSafeOff",
     "                self.last_lux = None;\n                self.issue(Brightness::OFF, Reason::InputTimeoutSafeOff, context);\n                return Handled;",
     "FAULT + INPUT_TIMEOUT issues a command (T-058, LGT-003.4)"),
    ("m3", "src/values.rs",
     "let level = 20 + 60 * lux / 1000;",
     "let level = 20 + (60 * lux + 999) / 1000;",
     "automatic brightness rounds up instead of down (LGT-002.4)"),
    ("m4", "src/machine.rs",
     "if self.pending.is_some() || self.confirmed_output == Some(target) {",
     "if self.confirmed_output == Some(target) {",
     "CMD rule 1 removed: a pending command is replaced (LGT-005.2)"),
    ("m5", "src/values.rs",
     "None => Self::FIRST,",
     "None => Self::FIRST.next(),",
     "command id wraps from 65535 to 2 (LGT-005.2)"),
    ("m6", "src/deadline.rs",
     "if !self.input_expired && t_ms >= input_due {",
     "if !self.input_expired && t_ms > input_due {",
     "input deadline fires 1 ms late (LGT-004.2)"),
]


BUILD = ROOT / "target" / "mutant-build"


def run(cmd: list[str], cwd: Path) -> subprocess.CompletedProcess[str]:
    env = dict(os.environ, CARGO_TARGET_DIR=str(BUILD))
    return subprocess.run(cmd, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def anonymise(text: str) -> str:
    return text.replace(str(ROOT), "<worktree>")


def main() -> int:
    LOGS.mkdir(exist_ok=True)
    harness = ROOT / "target" / "debug" / "kd-harness"
    all_detected = True
    try:
        for mid, rel, before, after, desc in MUTANTS:
            if WORK.exists():
                shutil.rmtree(WORK)
            shutil.copytree(SRC, WORK, ignore=shutil.ignore_patterns("target"))
            path = WORK / rel
            text = path.read_text(encoding="utf-8")
            if text.count(before) != 1:
                print(f"{mid}: mutation point not found exactly once in {rel}")
                return 2
            path.write_text(text.replace(before, after), encoding="utf-8")
            test = run(["cargo", "test", "--no-fail-fast", "--locked"], WORK)
            failed_tests = sorted(set(re.findall(r"^test (\S+) \.\.\. FAILED$", test.stdout, re.M)))
            build = run(["cargo", "build", "--locked", "--bin", "kdh-adapter"], WORK)
            adapter = BUILD / "debug" / "kdh-adapter"
            golden = None
            golden_summary = "not_run (adapter build failed)"
            failed_scenarios: list[str] = []
            if build.returncode == 0:
                golden = run([str(harness), "run", "--golden", "testdata/golden", "--max-diffs", "1",
                              "--", str(adapter)], ROOT)
                failed_scenarios = re.findall(r"^(?:FAIL|ERROR)\s+(\S+)", golden.stdout, re.M)
                golden_summary = f"exit {golden.returncode}, failed scenarios {failed_scenarios or 'none'}"
            detected = test.returncode != 0 and bool(failed_tests)
            all_detected &= detected
            line = (f"{mid}: {desc}\n  cargo test exit {test.returncode}, failed tests {failed_tests or 'none'}"
                    f"\n  golden: {golden_summary}\n  detected_by_tests: {detected}")
            print(line)
            (LOGS / f"mutant-{mid}.log").write_text(
                anonymise(f"{line}\n\n== cargo test stdout\n{test.stdout}\n== cargo test stderr (tail)\n"
                          f"{test.stderr[-3000:]}\n== golden\n{golden.stdout if golden else ''}"),
                encoding="utf-8")
    finally:
        if WORK.exists():
            shutil.rmtree(WORK)
    return 0 if all_detected else 1


if __name__ == "__main__":
    sys.exit(main())
