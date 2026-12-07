"""Deliberate defects for the kd-lighting-domain tests (Issue E07-02).

Each mutant edits one source file, runs `cargo test -p kd-lighting-domain
--locked` and restores the file. A mutant is "detected" when the test command
fails. Run from the repository root; writes a Markdown report to stdout.
"""

import pathlib
import subprocess
import sys

SRC = pathlib.Path("examples/cabin-lighting/domain/src")

# (id, purpose, file, [(old, new)])
MUTANTS = [
    ("brightness-pub-field", "LGT-002.1: the brightness field becomes public",
     "value.rs", [("pub struct Brightness(u8);", "pub struct Brightness(pub u8);")]),
    ("brightness-accepts-101", "LGT-002.1: TryFrom<u8> accepts 101",
     "value.rs", [("if raw <= Self::MAX_PERCENT {", "if raw <= Self::MAX_PERCENT + 1 {")]),
    ("brightness-u32-truncates", "LGT-002.2: TryFrom<u32> truncates modulo 256",
     "value.rs", [("u8::try_from(raw)\n            .map_err(|_| OutOfRange)\n            .and_then(Self::try_from)",
                   "Self::try_from(raw as u8)")]),
    ("auto-range-widened", "lighting.md §4: AutoBrightness accepts 81",
     "value.rs", [("(Self::MIN_PERCENT..=Self::MAX_PERCENT)", "(Self::MIN_PERCENT..=Self::MAX_PERCENT + 1)")]),
    ("command-id-u32-truncates", "LGT-005.5: TryFrom<u32> for CommandId truncates modulo 65536",
     "value.rs", [("u16::try_from(raw)\n            .map_err(|_| OutOfRange)", "u16::try_from(raw & 0xFFFF)\n            .map_err(|_| OutOfRange)")]),
    ("auto-takes-brightness", "LGT-001.2: AUTO carries a plain Brightness (as in baseline B)",
     "mode.rs", [("Auto(AutoBrightness),", "Auto(Brightness),"), ("Self::Auto(a) => a.brightness(),", "Self::Auto(a) => a,")]),
    ("set-takes-brightness", "ADR-0008 D-6: SET carries a plain Brightness (as in baseline B)",
     "command.rs", [("brightness: OnBrightness,", "brightness: Brightness,")]),
    ("state-pub-mode", "ADR-0008 S-8: the requested mode field of the state becomes public",
     "state.rs", [("    mode: RequestedMode,\n    confirmed_output", "    pub mode: RequestedMode,\n    confirmed_output")]),
]


def run_tests(*extra):
    p = subprocess.run(
        ["cargo", "test", "-p", "kd-lighting-domain", "--locked", "--no-fail-fast", *extra],
        capture_output=True, text=True,
    )
    out = p.stdout + p.stderr
    failing = sorted({line.split()[1] for line in out.splitlines()
                      if line.startswith("test ") and line.rstrip().endswith("FAILED") and len(line.split()) > 1})
    mismatch = sorted({line.strip() for line in out.splitlines()
                       if line.strip().startswith("test tests/compile_fail/") and not line.rstrip().endswith("ok")})
    return p.returncode, failing, mismatch, out


def main():
    rows = []
    all_detected = True
    base_code, _, _, _ = run_tests()
    for mid, purpose, fname, edits in MUTANTS:
        path = SRC / fname
        original = path.read_text()
        text = original
        for old, new in edits:
            if text.count(old) != 1:
                print(f"{mid}: pattern not found exactly once: {old!r}", file=sys.stderr)
                sys.exit(2)
            text = text.replace(old, new)
        try:
            path.write_text(text)
            code, failing, _, out = run_tests()
            # The compile-fail target alone, so that its verdict is visible
            # even when another test target stops compiling.
            cf_code, _, mismatch, cf_out = run_tests("--test", "compile_fail")
        finally:
            path.write_text(original)
        detected = code != 0
        all_detected &= detected
        if failing:
            where = ", ".join(failing)
        elif "could not compile" in out:
            where = "(a test target did not compile)"
        else:
            where = "-"
        trybuild = "<br>".join(m.replace("|", "\\|") for m in mismatch) or "-"
        rows.append(f"| `{mid}` | {purpose} | {code} | {'yes' if detected else 'NO'} | {where} | {cf_code} | {trybuild} |")
        print(f"--- {mid} exit={code} compile_fail-only exit={cf_code}", file=sys.stderr)
        print(out[-3000:], file=sys.stderr)
        print(cf_out[-3000:], file=sys.stderr)
    after_code, _, _, _ = run_tests()
    print("# Deliberate defects (E07-02)\n")
    print(f"Unmutated run before: exit {base_code}. Unmutated run after restoring: exit {after_code}.\n")
    print("`exit`: `cargo test -p kd-lighting-domain --locked --no-fail-fast`. "
          "`compile_fail exit`: the same with `--test compile_fail` only.\n")
    print("| mutant | defect | exit | detected | failing test functions | compile_fail exit | trybuild cases not ok |")
    print("|---|---|---|---|---|---|---|")
    print("\n".join(rows))
    print(f"\nAll detected: {all_detected}")
    sys.exit(0 if all_detected and base_code == 0 and after_code == 0 else 1)


if __name__ == "__main__":
    main()
