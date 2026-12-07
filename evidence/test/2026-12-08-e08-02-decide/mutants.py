#!/usr/bin/env python3
"""Deliberate defects in src/decide.rs (Issue E08-02).

Each mutant changes one rule of the transition table; `cargo test -p
kd-lighting-domain --test golden --test properties` must FAIL for each. The
original file is restored after every mutant. Run from the repository root.
Prints a Markdown table; exits 1 if a mutant survived.
"""
import pathlib
import subprocess
import sys

SRC = pathlib.Path("examples/cabin-lighting/domain/src/decide.rs")
CMD = ["cargo", "test", "-p", "kd-lighting-domain", "--locked", "--no-fail-fast", "--test", "golden", "--test", "properties"]

MUTANTS = [
    ("M1", "CMD(t) rule 1 removed: a pending command no longer blocks a new one (LGT-005.2)",
     "        (Some(_), Some(_) | None) => (s, Command::NoChange),\n        (None, Some(confirmed)) if confirmed == target => (s, Command::NoChange),\n        (None, Some(_) | None) => {\n",
     "        (None, Some(confirmed)) if confirmed == target => (s, Command::NoChange),\n        (Some(_) | None, Some(_) | None) => {\n"),
    ("M2", "CMD(t) rule 2 removed: an equal confirmed output still issues a command",
     "        (None, Some(confirmed)) if confirmed == target => (s, Command::NoChange),\n",
     "        (None, Some(confirmed)) if confirmed != confirmed => (s, Command::NoChange),\n"),
    ("M3", "FAULT accepts REQ_MANUAL (LGT-003.1)",
     "            // T-054 (LGT-003.1)\n            RequestedMode::Fault(_) => Transition::Rejected(RejectedReason::FaultActive),\n",
     "            // T-054 (LGT-003.1)\n            RequestedMode::Fault(_) => accepted_cmd(s.with_mode(RequestedMode::Manual(b)), b, AcceptedReason::Ok),\n"),
    ("M4", "recovery condition accepts an unknown confirmed output (LGT-003.2)",
     "        (None, None) | (Some(_), Some(_) | None) => false,\n",
     "        (None, None) => true,\n        (Some(_), Some(_) | None) => false,\n"),
    ("M5", "INPUT_TIMEOUT keeps the last ambient light (LGT-004.1)",
     "        ValidEvent::InputTimeout => {\n            let s = s.with_last_lux(None);\n",
     "        ValidEvent::InputTimeout => {\n"),
    ("M6", "failure acknowledgement keeps the confirmed output (LGT-005.4)",
     "    let s = s.with_confirmed_output(None).with_pending(None);\n",
     "    let s = s.with_pending(None);\n"),
    ("M7", "FAULT re-issues OFF on a failed OFF command (LGT-003.4, RT-01)",
     "        RequestedMode::Fault(_) => safe_side_no_change(s, in_fault),\n",
     "        RequestedMode::Fault(_) => safe_side_cmd(s, Brightness::OFF, in_fault),\n"),
    ("M8", "range check of the command ID truncates modulo 65536 (LGT-005.5)",
     "    CommandId::try_from(raw).map_err(|OutOfRange| InputError::InvalidCommandId)\n",
     "    CommandId::try_from(raw & 0xFFFF).map_err(|OutOfRange| InputError::InvalidCommandId)\n"),
]


def main() -> int:
    original = SRC.read_text(encoding="utf-8")
    rows = []
    ok = True
    try:
        for mid, desc, old, new in MUTANTS:
            if original.count(old) != 1:
                print(f"{mid}: pattern found {original.count(old)} times", file=sys.stderr)
                return 2
            SRC.write_text(original.replace(old, new, 1), encoding="utf-8")
            r = subprocess.run(CMD, capture_output=True, text=True)
            out = r.stdout + r.stderr
            failed = [l.split()[1] for l in out.splitlines() if l.startswith("test ") and l.endswith("FAILED")]
            detected = r.returncode != 0 and bool(failed)
            ok &= detected
            rows.append((mid, desc, r.returncode, ", ".join(failed) or "-", "detected" if detected else "NOT detected"))
            sys.stderr.write(f"--- {mid} exit={r.returncode}\n{out}\n")
    finally:
        SRC.write_text(original, encoding="utf-8")
    print("| mutant | defect | cargo test exit | failing tests | result |")
    print("|---|---|---|---|---|")
    for row in rows:
        print("| " + " | ".join(str(c) for c in row) + " |")
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
