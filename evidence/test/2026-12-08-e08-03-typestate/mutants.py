"""Deliberate defects for the kd-lighting-app typestate tests (Issue E08-03).

Each mutant edits files, runs `cargo test -p kd-lighting-app --locked
--no-fail-fast` and restores the files. A mutant is "detected" when the test
command fails. Run from the repository root; writes a Markdown report to
stdout.

Mutants M1-M5 weaken the typestate in src/procedure.rs (each re-allows one
forbidden operation of ADR-0008 TS-1). M6-M8 change the test set itself:
M6 simulates a compiler message change (as after a toolchain update), M7 a
case that fails for a different reason than declared, M8 a forbidden
operation left without a case.
"""

import pathlib
import subprocess
import sys

APP = pathlib.Path("examples/cabin-lighting/app")
SRC = APP / "src/procedure.rs"
CF = APP / "tests/compile_fail"

HANDLE_STUB = (
    "    pub fn handle<R>(&mut self, event: LightingEvent, "
    "step: impl FnOnce(&LightingState, LightingEvent) -> (LightingState, R)) -> R {\n"
    "        step(&LightingState::initial(), event).1\n"
    "    }\n"
)

# (id, purpose, [(file, old, new)])
MUTANTS = [
    ("M1-copyable-stages", "F3/F4: the procedure and its stages become Copy",
     [(SRC, "#[derive(Debug)]\npub struct Unconfigured", "#[derive(Debug, Clone, Copy)]\npub struct Unconfigured"),
      (SRC, "#[derive(Debug)]\npub struct Configured", "#[derive(Debug, Clone, Copy)]\npub struct Configured"),
      (SRC, "#[derive(Debug)]\npub struct Running", "#[derive(Debug, Clone, Copy)]\npub struct Running"),
      (SRC, "#[derive(Debug)]\n#[must_use", "#[derive(Debug, Clone, Copy)]\n#[must_use")]),
    ("M2-handle-when-configured", "F2: `handle` is also offered before start",
     [(SRC, "impl LightingProcedure<Configured> {\n", "impl LightingProcedure<Configured> {\n" + HANDLE_STUB)]),
    ("M3-handle-when-unconfigured", "F1: `handle` is also offered before configuration",
     [(SRC, "impl LightingProcedure<Unconfigured> {\n", "impl LightingProcedure<Unconfigured> {\n" + HANDLE_STUB)]),
    ("M4-configure-by-reference", "F3: `configure` borrows instead of consuming",
     [(SRC, "pub const fn configure(self,", "pub const fn configure(&self,")]),
    ("M5-running-public-fields", "F1/F2: a running stage can be built directly",
     [(SRC, "    config: DeadlineConfig,\n    started_at_ms: u64,\n    state: LightingState,\n}",
       "    pub config: DeadlineConfig,\n    pub started_at_ms: u64,\n    pub state: LightingState,\n}")]),
    ("M6-stderr-drift", "toolchain update: one expected message differs",
     [(CF / "ts1_f1_handle_before_configure.stderr", "method not found in", "method not found for")]),
    ("M7-wrong-declared-code", "a case declares a code its .stderr does not have",
     [(CF / "ts1_f2_handle_before_start.rs", "expected-error: E0599", "expected-error: E0308")]),
    ("M8-f2-uncovered", "no case declares TS1-F2",
     [(CF / "ts1_f2_handle_before_start.rs", "forbids: TS1-F2", "forbids: TS1-F1"),
      (CF / "ts1_running_stage_literal.rs", "forbids: TS1-F1, TS1-F2", "forbids: TS1-F1")]),
]


def run_tests(*extra):
    p = subprocess.run(
        ["cargo", "test", "-p", "kd-lighting-app", "--locked", "--no-fail-fast", *extra],
        capture_output=True, text=True,
    )
    out = p.stdout + p.stderr
    failing = sorted({line.split()[1] for line in out.splitlines()
                      if line.startswith("test ") and line.rstrip().endswith("FAILED") and len(line.split()) > 1})
    not_ok = sorted({line.strip() for line in out.splitlines()
                     if line.strip().startswith("test tests/compile_fail/") and not line.rstrip().endswith("ok")})
    return p.returncode, failing, not_ok, out


def main():
    rows = []
    all_detected = True
    base_code, _, _, _ = run_tests()
    for mid, purpose, edits in MUTANTS:
        originals = {}
        for path, old, new in edits:
            originals.setdefault(path, path.read_text())
            current = path.read_text()
            if current.count(old) != 1:
                print(f"{mid}: pattern not found exactly once in {path}: {old!r}", file=sys.stderr)
                for p, t in originals.items():
                    p.write_text(t)
                sys.exit(2)
            path.write_text(current.replace(old, new))
        try:
            code, failing, not_ok, out = run_tests()
        finally:
            for path, text in originals.items():
                path.write_text(text)
        detected = code != 0
        all_detected &= detected
        where = ", ".join(failing) if failing else ("(a test target did not compile)" if "could not compile" in out else "-")
        trybuild = "<br>".join(m.replace("|", "\\|") for m in not_ok) or "-"
        rows.append(f"| `{mid}` | {purpose} | {code} | {'yes' if detected else 'NO'} | {where} | {trybuild} |")
        print(f"--- {mid} exit={code}", file=sys.stderr)
        print(out[-4000:], file=sys.stderr)
    after_code, _, _, _ = run_tests()
    print("# Deliberate defects (E08-03)\n")
    print(f"Unmutated run before: exit {base_code}. Unmutated run after restoring: exit {after_code}.\n")
    print("`exit`: `cargo test -p kd-lighting-app --locked --no-fail-fast`.\n")
    print("| mutant | defect | exit | detected | failing test functions | trybuild cases not ok |")
    print("|---|---|---|---|---|---|")
    print("\n".join(rows))
    print(f"\nAll detected: {all_detected}")
    sys.exit(0 if all_detected and base_code == 0 and after_code == 0 else 1)


if __name__ == "__main__":
    main()
