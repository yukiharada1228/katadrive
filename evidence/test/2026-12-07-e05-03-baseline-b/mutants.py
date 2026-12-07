#!/usr/bin/env python3
"""Deliberate-defect check of baseline B (Issue E05-03).

Copies benchmarks/rust to a temporary directory laid out like the repository
(docs/ and testdata/ are symlinked), applies one hand-written defect at a
time, and runs (a) `cargo test --locked` and (b) kd-harness over the golden
scenarios. A defect counts as detected by a layer when that layer fails.

Also checks the negative cases of benchmarks/rust/check.sh step 5 (a library
that names `alloc`, a normal dependency).

Usage (from the repository root, after `cargo build -p kd-harness --bins`):
    python3 evidence/test/2026-12-07-e05-03-baseline-b/mutants.py
Prints a Markdown table. Paths in the output are relative.
"""

import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]

# (name, file, old, new, what it breaks)
MUTANTS = [
    ("cmd-rule2", "src/decision.rs",
     "if s.pending().is_some() || s.confirmed() == Some(target) {",
     "if s.pending().is_some() {",
     "CMD(t) rule 2 removed (re-issues when output already confirmed)"),
    ("reset-ignores-pending", "src/decision.rs",
     "} else if s.pending().is_none() && s.confirmed() == Some(Brightness::OFF) {",
     "} else if s.confirmed() == Some(Brightness::OFF) {",
     "recovery condition ignores the pending command (LGT-003.2)"),
    ("fault-timeout-issues-off", "src/decision.rs",
     "(SafeSide, Reason::InputTimeoutSafeOff, CommandRule::None)",
     "(SafeSide, Reason::InputTimeoutSafeOff, CommandRule::Cmd(Brightness::OFF))",
     "INPUT_TIMEOUT in FAULT issues OFF (LGT-003.4)"),
    ("brightness-101", "src/values.rs",
     "Ok(p) if p <= Self::MAX_PERCENT => Ok(Self(p)),",
     "Ok(p) if p <= Self::MAX_PERCENT + 1 => Ok(Self(p)),",
     "brightness 101 accepted (LGT-002.1)"),
    ("id-mod-65536", "src/values.rs",
     "u16::try_from(raw)\n            .ok()",
     "u16::try_from(raw & 0xFFFF)\n            .ok()",
     "command ID truncated modulo 65536 (LGT-005.5)"),
    ("fail-keeps-confirmed", "src/decision.rs",
     "    s.set_confirmed(None);\n    s.take_pending();",
     "    s.take_pending();",
     "matching failure keeps the confirmed output (LGT-005.4)"),
    ("input-deadline-strict", "src/deadline.rs",
     "if !self.input_generated && t_ms >= input_due {",
     "if !self.input_generated && t_ms > input_due {",
     "input deadline needs > 500 ms (LGT-004.2)"),
]

NEGATIVE_STEP5 = [
    ("uses-alloc", "src/lib.rs", "#![no_std]\n", "#![no_std]\nextern crate alloc;\n"),
    ("normal-dependency", "Cargo.toml", "[dependencies]\n", '[dependencies]\nproptest = { version = "=1.12.0", default-features = false, features = ["std"] }\n'),
]


def run(cmd, cwd, env=None):
    p = subprocess.run(cmd, cwd=cwd, env=env, stdout=subprocess.PIPE,
                       stderr=subprocess.STDOUT, text=True)
    return p.returncode, p.stdout


def make_repo(tmp):
    repo = Path(tmp) / "repo"
    (repo / "benchmarks").mkdir(parents=True)
    shutil.copytree(ROOT / "benchmarks/rust", repo / "benchmarks/rust",
                    ignore=shutil.ignore_patterns("target"))
    for d in ("docs", "testdata"):
        os.symlink(ROOT / d, repo / d)
    return repo / "benchmarks/rust"


def patch(path, old, new):
    text = path.read_text()
    if text.count(old) != 1:
        sys.exit(f"mutant anchor not found exactly once in {path.name}: {old!r}")
    path.write_text(text.replace(old, new))


def main():
    harness = ROOT / "target/debug/kd-harness"
    if not harness.exists():
        sys.exit("build kd-harness first: cargo build -p kd-harness --locked --bins")
    env = dict(os.environ)
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        env["CARGO_TARGET_DIR"] = str(Path(tmp) / "target")
        crate = make_repo(tmp)
        pristine = {p: p.read_text() for p in crate.rglob("*") if p.is_file()}

        def reset():
            for p, t in pristine.items():
                p.write_text(t)

        def golden():
            code, out = run(["cargo", "build", "--locked", "--quiet", "--bin",
                             "baseline-b-adapter"], crate, env)
            if code != 0:
                return "build failed", out
            adapter = Path(env["CARGO_TARGET_DIR"]) / "debug/baseline-b-adapter"
            code, out = run([str(harness), "run", "--golden",
                             str(ROOT / "testdata/golden"), "--", str(adapter)], ROOT)
            bad = [l.split()[1] for l in out.splitlines() if l.startswith(("FAIL", "ERROR"))]
            return ("passed" if code == 0 else "failed: " + " ".join(bad)), out

        def tests():
            code, out = run(["cargo", "test", "--locked", "--no-fail-fast"], crate, env)
            failed = sorted({l.split()[1] for l in out.splitlines()
                             if l.startswith("test ") and l.rstrip().endswith("FAILED")})
            return ("passed" if code == 0 else "failed"), failed

        t, _ = tests()
        g, _ = golden()
        rows.append(("(none)", "unmodified", t, "-", g))
        for name, rel, old, new, what in MUTANTS:
            reset()
            patch(crate / rel, old, new)
            t, failed = tests()
            g, _ = golden()
            shown = ", ".join(failed[:4]) + (" ..." if len(failed) > 4 else "")
            rows.append((name, what, t, f"{len(failed)}: {shown}" if failed else "-", g))
        reset()

        print("| mutant | defect | cargo test | failing tests (count: first names) | golden |")
        print("|---|---|---|---|---|")
        for r in rows:
            print("| " + " | ".join(r) + " |")

        # Negative cases of check.sh step 5, using the same commands.
        print()
        print("| negative case of check.sh step 5 | detected |")
        print("|---|---|")
        for name, rel, old, new in NEGATIVE_STEP5:
            reset()
            patch(crate / rel, old, new)
            if name == "uses-alloc":
                code, _ = run(["grep", "-rnE", r"\b(extern crate (alloc|std)|alloc::|std::)",
                               "src", "--include=*.rs", "--exclude-dir=bin"], crate)
                detected = code == 0
            else:
                code, out = run(["cargo", "tree", "-e", "normal,build", "--prefix", "none",
                                 "--target", "thumbv7em-none-eabihf"], crate, env)
                lines = {l for l in out.splitlines() if l.strip()}
                detected = code == 0 and any(not l.startswith("baseline-b ") for l in lines)
            print(f"| {name} | {'yes' if detected else 'NO'} |")
        reset()


if __name__ == "__main__":
    main()
