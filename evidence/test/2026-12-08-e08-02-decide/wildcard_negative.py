#!/usr/bin/env python3
"""Negative examples for the no-wildcard rule (Issue E08-02, CORE-03).

Each case inserts a wildcard arm into src/decide.rs, runs clippy with the
same flags as CI (scripts/ci/check.sh clippy, restricted to the crate with
-p) and expects it to FAIL with the named denied lint. The original file is
restored after every case, and a control run on the unmodified file must
pass. Run from the repository root. Prints a Markdown table; exits 1 if any
case was not detected.
"""
import pathlib
import subprocess
import sys

SRC = pathlib.Path("examples/cabin-lighting/domain/src/decide.rs")
CMD = ["cargo", "clippy", "-p", "kd-lighting-domain", "--all-targets", "--locked", "--", "-D", "warnings"]

RESET_ARMS = """            // T-017, T-034, T-051
            RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                Transition::Ignored(IgnoredReason::NotInFault)
            }
            RequestedMode::Fault(_) => {"""

RESET_END = """                    Transition::Rejected(RejectedReason::RecoveryConditionNotMet)
                }
            }
        },"""

CASES = [
    (
        "W1",
        "`_ =>` replaces the OFF/MANUAL/AUTO arm of RESET (covers 3 variants)",
        [
            (RESET_ARMS, "            RequestedMode::Fault(_) => {"),
            (
                RESET_END,
                RESET_END[: -len("        },")]
                + "            _ => Transition::Ignored(IgnoredReason::NotInFault),\n        },",
            ),
        ],
        "wildcard_enum_match_arm",
    ),
    (
        "W2",
        "`_ =>` replaces the FAULT arm of REQ_AUTO (covers 1 variant)",
        [
            (
                "            // T-055 (LGT-003.1)\n"
                "            RequestedMode::Fault(_) => Transition::Rejected(RejectedReason::FaultActive),\n",
                "            _ => Transition::Rejected(RejectedReason::FaultActive),\n",
            )
        ],
        "match_wildcard_for_single_variants",
    ),
    (
        "W3",
        "`_ =>` replaces the RESET arm of validate (event enum, covers 1 variant)",
        [
            (
                "        LightingEvent::Reset => Ok(ValidEvent::Reset),\n",
                "        _ => Ok(ValidEvent::Reset),\n",
            )
        ],
        "match_wildcard_for_single_variants",
    ),
]


def main() -> int:
    original = SRC.read_text(encoding="utf-8")
    rows = []
    ok = True
    try:
        for cid, desc, edits, lint in CASES:
            text = original
            for old, new in edits:
                if old not in text:
                    print(f"{cid}: pattern not found", file=sys.stderr)
                    return 2
                text = text.replace(old, new, 1)
            SRC.write_text(text, encoding="utf-8")
            r = subprocess.run(CMD, capture_output=True, text=True)
            out = r.stdout + r.stderr
            detected = r.returncode != 0 and ("clippy::" + lint.replace("_", "-")) in out
            ok &= detected
            rows.append((cid, desc, r.returncode, lint, "detected" if detected else "NOT detected"))
            sys.stderr.write(f"--- {cid} exit={r.returncode}\n{out}\n")
    finally:
        SRC.write_text(original, encoding="utf-8")
    r = subprocess.run(CMD, capture_output=True, text=True)
    sys.stderr.write(f"--- C0 exit={r.returncode}\n{r.stdout}{r.stderr}\n")
    rows.append(("C0", "unmodified src/decide.rs (control)", r.returncode, "-", "passed" if r.returncode == 0 else "FAILED"))
    ok &= r.returncode == 0
    print("| case | change | clippy exit | expected lint | result |")
    print("|---|---|---|---|---|")
    for row in rows:
        print("| " + " | ".join(str(c) for c in row) + " |")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
