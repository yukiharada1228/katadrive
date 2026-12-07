"""Comparison of typestate and run-time checks (Issue E08-03).

Run from the repository root with a scratch directory as the only argument:
    python3 evidence/test/2026-12-08-e08-03-typestate/compare.py <scratch-dir>
Writes a Markdown report to stdout. Uses the rustc selected by
rust-toolchain.toml.

Line count: lines that are not blank and do not start with `//` after
leading spaces (doc comments and comments are excluded). Attributes and
lines with only braces are counted.
"""

import pathlib
import re
import subprocess
import sys

E = pathlib.Path("evidence/test/2026-12-08-e08-03-typestate")
APP = pathlib.Path("examples/cabin-lighting/app")
STAGE_MARKER = "/// Stage: nothing has been set yet."


def code_lines(text):
    return sum(1 for line in text.splitlines()
               if line.strip() and not line.strip().startswith("//"))


def rustc(args, cwd=None):
    p = subprocess.run(["rustc", "--edition", "2024", *args], capture_output=True, text=True, cwd=cwd)
    return p.returncode, p.stderr


def first_error(stderr):
    for line in stderr.splitlines():
        if line.startswith("error"):
            return line
    return "-"


def main():
    scratch = pathlib.Path(sys.argv[1])
    scratch.mkdir(parents=True, exist_ok=True)
    out = []
    ok = True

    # 1. TS-1: code size.
    src = (APP / "src/procedure.rs").read_text()
    idx = src.index(STAGE_MARKER)
    shared = code_lines(src[:idx])
    typestate = code_lines(src[idx:])
    runtime = code_lines((APP / "tests/runtime_check_variant/procedure.rs").read_text())
    cases = sorted((APP / "tests/compile_fail").glob("*.rs"))
    case_lines = sum(code_lines(p.read_text()) for p in cases)
    rt_tests = (APP / "tests/runtime_check.rs").read_text()
    rt_f_tests = len(re.findall(r"#\[test\]\s*fn f[1-4]_", rt_tests))
    rt_lines = code_lines(rt_tests)
    out.append("# Typestate vs run-time check (E08-03)\n")
    out.append("## TS-1: code size (non-blank, non-comment lines)\n")
    out.append("| item | typestate (`src/procedure.rs`) | run-time check (`tests/runtime_check_variant/procedure.rs`) |")
    out.append("|---|---|---|")
    out.append(f"| order handling (stages, procedure, operations) | {typestate} | {runtime} |")
    out.append(f"| shared `DeadlineConfig` and its error (not counted above) | {shared} | (reuses the library type) |")
    out.append(f"| tests of the forbidden operations | {len(cases)} compile-fail cases, {case_lines} lines (+ `.stderr` files) | {rt_f_tests} test functions for F1-F4 in `tests/runtime_check.rs` ({rt_lines} lines incl. the valid sequence) |")
    out.append("")

    # 2. Run-time variant: what an unwrapping caller sees.
    code, err = rustc(["-o", str(scratch / "unwrap_msg"), str(E / "sketches/runtime_unwrap_message.rs")])
    ok &= code == 0
    run = subprocess.run([str(scratch / "unwrap_msg")], capture_output=True, text=True)
    lines = run.stderr.splitlines()
    at = next((i for i, l in enumerate(lines) if "panicked at" in l), None)
    msg = lines[at + 1] if at is not None and at + 1 < len(lines) else "-"
    out.append("## TS-1: run-time variant message when unwrapped\n")
    out.append(f"compile exit {code}; run exit {run.returncode}; panic line: `{msg}`\n")

    # 3. TS-2 sketches.
    out.append("## TS-2: sketches (decide -> notify -> execute)\n")
    out.append("| sketch | lines | compiles | `notify` removed: compiles? | first error |")
    out.append("|---|---|---|---|---|")
    blocks = []
    ts = (E / "sketches/ts2_typestate.rs").read_text()
    pl = (E / "sketches/ts2_plain.rs").read_text()
    variants = [
        ("ts2_typestate", ts, ".decide(event).notify(monitor, now_ms).execute(output)", ".decide(event).execute(output)"),
        ("ts2_plain", pl, "    monitor.notify(now_ms, d);\n", ""),
    ]
    for name, text, old, new in variants:
        assert text.count(old) == 1, name
        good = scratch / f"{name}.rs"
        bad = scratch / f"{name}_skip_notify.rs"
        good.write_text(text)
        bad.write_text(text.replace(old, new))
        c1, e1 = rustc(["--crate-type", "lib", "-o", str(scratch / f"lib{name}.rlib"), str(good)])
        c2, e2 = rustc(["--crate-type", "lib", "-o", str(scratch / f"lib{name}_skip.rlib"), str(bad)])
        (scratch / f"{name}_skip_notify.stderr").write_text(e2)
        ok &= c1 == 0
        out.append(f"| `{name}` | {code_lines(text)} | {'yes' if c1 == 0 else 'NO'} (exit {c1}) | "
                   f"{'yes' if c2 == 0 else 'no'} (exit {c2}) | `{first_error(e2)}` |")
        if c2 != 0:
            blocks.append(f"Compiler output for `{name}` with `notify` removed:\n\n```text\n{e2.strip()}\n```\n")
    out.append("")
    out.extend(blocks)
    out.append(f"\nAll sketches compiled: {ok}")
    print("\n".join(out))
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
