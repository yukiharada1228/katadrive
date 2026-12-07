#!/usr/bin/env python3
"""Mutation smoke test of the baseline A test suite (Issue E05-02).

Applies one hand-written defect at a time to a copy of src/, rebuilds the
unit/boundary/property test binary against the mutated copy, and requires the
test binary to FAIL. The defects were chosen as mistakes that are easy to make
in this example (see README.md section 6.3). This is a smoke check of test
sensitivity, not a mutation-testing tool: the mutants are few and hand-picked.

Each replacement string must occur exactly once in the original source, so a
change of the source that makes a mutant stale is reported instead of being
silently skipped.

Usage (from benchmarks/c): scripts/mutation_smoke.py --cc CC --cflags "..." --out DIR
"""

from __future__ import annotations

import argparse
import shlex
import shutil
import subprocess
import sys
from pathlib import Path

# (name, file, original text, mutated text, requirement the defect breaks)
MUTANTS = [
    (
        "id-wrap-to-zero",
        "src/kd_lighting.c",
        "? (uint16_t)KD_COMMAND_ID_MIN",
        "? (uint16_t)0U",
        "LGT-005.2",
    ),
    (
        "brightness-off-by-one",
        "src/kd_lighting.c",
        "if (raw > KD_BRIGHTNESS_MAX) {",
        "if (raw > (KD_BRIGHTNESS_MAX + 1U)) {",
        "LGT-002.1",
    ),
    (
        "lux-limit-off-by-one",
        "src/kd_lighting.c",
        "if (raw > KD_LUX_MAX) {",
        "if (raw > (KD_LUX_MAX + 1U)) {",
        "LGT-002.3",
    ),
    (
        "replace-pending-command",
        "src/kd_lighting.c",
        "return c; /* rule 1: never replace a pending command (LGT-005.2) */",
        "(void)0; /* mutant: pending command replaced */",
        "LGT-005.2",
    ),
    (
        "reset-ignores-pending",
        "src/kd_lighting.c",
        "if (!state->pending.present && state->confirmed.known && (state->confirmed.value.percent == 0U)) {",
        "if (state->confirmed.known && (state->confirmed.value.percent == 0U)) {",
        "LGT-003.2",
    ),
    (
        "fault-input-timeout-issues-off",
        "src/kd_lighting.c",
        "    /* T-058: FAULT keeps its mode and issues nothing (LGT-003.4) */\n",
        "    if (state->mode.tag == KD_MODE_FAULT) { d.command = cmd(&d.next, zero_brightness()); }\n",
        "LGT-003.4",
    ),
    (
        "fault-ack-ok-follows-target",
        "src/kd_lighting.c",
        "    /* T-060: no command in FAULT */\n",
        "    if (state->mode.tag == KD_MODE_FAULT) { d.command = cmd(&d.next, target_output(&d.next.mode)); }\n",
        "LGT-003.4",
    ),
    (
        "auto-without-cap",
        "src/kd_lighting.c",
        "const uint32_t capped = (lux.lux < KD_AUTO_LUX_KNEE) ? lux.lux : KD_AUTO_LUX_KNEE;",
        "const uint32_t capped = lux.lux % (KD_AUTO_LUX_KNEE + 1U);",
        "LGT-002.4",
    ),
    (
        "input-deadline-strict",
        "src/kd_deadline.c",
        "((t_ms - next.input_origin_ms) >= next.input_deadline_ms)",
        "((t_ms - next.input_origin_ms) > next.input_deadline_ms)",
        "LGT-004.2",
    ),
    (
        "error-refreshes-input-origin",
        "src/kd_deadline.c",
        "(notify->decision != KD_DECISION_ERROR)",
        "(notify->decision != KD_DECISION_IGNORED)",
        "LGT-004.2",
    ),
]


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cc", default="cc")
    ap.add_argument("--cflags", default="-std=c11 -O2")
    ap.add_argument("--out", required=True)
    args = ap.parse_args()

    out = Path(args.out)
    cflags = shlex.split(args.cflags)
    failures = 0
    for name, rel, old, new, req in MUTANTS:
        work = out / "mutants" / name
        if work.exists():
            shutil.rmtree(work)
        (work / "src").mkdir(parents=True)
        for src in Path("src").glob("*.c"):
            shutil.copy(src, work / "src" / src.name)
        target = work / rel
        text = target.read_text()
        if text.count(old) != 1:
            print(f"STALE   {name}: pattern occurs {text.count(old)} times in {rel}")
            failures += 1
            continue
        target.write_text(text.replace(old, new))
        exe = work / "test_lighting"
        build = subprocess.run(
            [args.cc, "-Iinclude", *cflags, "-w", "-o", str(exe), "tests/test_lighting.c", *map(str, sorted((work / "src").glob("*.c")))],
            capture_output=True,
            text=True,
        )
        if build.returncode != 0:
            print(f"BUILD   {name}: mutant does not compile\n{build.stderr}")
            failures += 1
            continue
        run = subprocess.run([str(exe)], capture_output=True, text=True)
        failed_tests = [line.split()[2] for line in run.stdout.splitlines() if line.startswith("FAIL")]
        if run.returncode != 0 and failed_tests:
            print(f"killed  {name:32s} [{req}] by {', '.join(failed_tests)}")
        else:
            print(f"SURVIVED {name:31s} [{req}]")
            failures += 1
    print(f"summary: {len(MUTANTS)} mutants, {len(MUTANTS) - failures} killed, {failures} survived or stale")
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
