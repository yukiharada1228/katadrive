#!/usr/bin/env python3
"""Self-test of scripts/no-std/check.py with negative examples (Issue E10-01, CORE-01).

Each case copies the repository (tracked and untracked, non-ignored files) to a
temporary directory, applies one mutation and runs the copy's check.py there.
The unmodified copy must pass; every negative example must fail, with the
expected steps failed (and, where stated, other steps passed, to show which
step catches it). The repository itself is never modified.

Cases:
  positive            no mutation                                -> exit 0
  domain-alloc        domain uses alloc::boxed::Box              -> NS-2, NS-3 fail
  app-alloc           application (shell) uses alloc::vec::Vec   -> NS-2, NS-3 fail
  dep-alloc           domain calls a dependency that uses alloc  -> NS-2 fails;
                      (the domain source itself is clean)           NS-3, NS-4 pass
  dep-std-feature     domain depends on a crate whose default
                      feature is `std`                           -> NS-4 fails
  domain-feature      domain declares a Cargo feature            -> NS-5 fails
  domain-extern-std   domain writes `extern crate std;`          -> NS-1, NS-3 fail

Usage: python3 scripts/no-std/selftest.py [case ...]   (default: all cases)
Exit code: 0 only if every case behaved as expected.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DOMAIN = "examples/cabin-lighting/domain"
APP = "examples/cabin-lighting/app"


def append(root: Path, rel: str, text: str) -> None:
    path = root / rel
    path.write_text(path.read_text() + text)


def add_dependency(root: Path, crate_toml: str, line: str) -> None:
    path = root / crate_toml
    text = path.read_text()
    assert "\n[dependencies]\n" in text, f"no [dependencies] table in {crate_toml}"
    path.write_text(text.replace("\n[dependencies]\n", f"\n[dependencies]\n{line}\n", 1))


def new_crate(root: Path, rel: str, name: str, lib: str, extra_toml: str = "") -> None:
    d = root / rel
    (d / "src").mkdir(parents=True)
    (d / "Cargo.toml").write_text(
        f'[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2024"\n'
        f'publish = false\n{extra_toml}')
    (d / "src" / "lib.rs").write_text(lib)


def relock(root: Path) -> None:
    # Path-only dependencies: no network access is needed.
    subprocess.run(["cargo", "update", "--workspace", "--offline"], cwd=root, check=True,
                   capture_output=True)


def m_domain_alloc(root: Path) -> None:
    append(root, f"{DOMAIN}/src/lib.rs",
           "\nextern crate alloc;\n/// Negative example (E10-01 self-test).\n"
           "pub fn negative_boxed() -> alloc::boxed::Box<u8> {\n"
           "    alloc::boxed::Box::new(1)\n}\n")


def m_app_alloc(root: Path) -> None:
    append(root, f"{APP}/src/lib.rs",
           "\nextern crate alloc;\n/// Negative example (E10-01 self-test).\n"
           "pub fn negative_vec() -> alloc::vec::Vec<u8> {\n"
           "    alloc::vec::Vec::new()\n}\n")


def m_dep_alloc(root: Path) -> None:
    new_crate(root, "negative/alloc-dep", "kd-negative-alloc-dep",
              "#![no_std]\nextern crate alloc;\n/// Uses the heap.\n"
              "pub fn len() -> usize {\n    alloc::vec![1_u8, 2].len()\n}\n")
    add_dependency(root, f"{DOMAIN}/Cargo.toml",
                   'kd-negative-alloc-dep = { path = "../../../negative/alloc-dep" }')
    append(root, f"{DOMAIN}/src/lib.rs",
           "\n/// Negative example (E10-01 self-test).\n"
           "pub fn negative_len() -> usize {\n    kd_negative_alloc_dep::len()\n}\n")
    relock(root)


def m_dep_std_feature(root: Path) -> None:
    new_crate(root, "negative/std-dep", "kd-negative-std-dep",
              '#![cfg_attr(not(feature = "std"), no_std)]\n/// One.\n'
              "pub fn one() -> u8 {\n    1\n}\n",
              '\n[features]\ndefault = ["std"]\nstd = []\n')
    add_dependency(root, f"{DOMAIN}/Cargo.toml",
                   'kd-negative-std-dep = { path = "../../../negative/std-dep" }')
    relock(root)


def m_domain_feature(root: Path) -> None:
    append(root, f"{DOMAIN}/Cargo.toml", "\n[features]\nnegative-extra = []\n")


def m_domain_extern_std(root: Path) -> None:
    append(root, f"{DOMAIN}/src/lib.rs", "\nextern crate std;\n")


# name -> (mutation, steps that must fail, steps that must pass)
CASES = {
    "positive": (None, set(), {"NS-1", "NS-2", "NS-3", "NS-4", "NS-5"}),
    "domain-alloc": (m_domain_alloc, {"NS-2", "NS-3"}, set()),
    "app-alloc": (m_app_alloc, {"NS-2", "NS-3"}, set()),
    "dep-alloc": (m_dep_alloc, {"NS-2"}, {"NS-3", "NS-4"}),
    "dep-std-feature": (m_dep_std_feature, {"NS-4"}, set()),
    "domain-feature": (m_domain_feature, {"NS-5"}, set()),
    "domain-extern-std": (m_domain_extern_std, {"NS-1", "NS-3"}, set()),
}


def copy_repo(dest: Path) -> None:
    files = subprocess.run(["git", "ls-files", "-co", "--exclude-standard", "-z"],
                           cwd=ROOT, check=True, capture_output=True).stdout
    for rel in filter(None, files.decode().split("\0")):
        src = ROOT / rel
        if not src.is_file():
            continue  # deleted in the working tree
        dst = dest / rel
        dst.parent.mkdir(parents=True, exist_ok=True)
        dst.write_bytes(src.read_bytes())
        dst.chmod(src.stat().st_mode)


def run_case(name: str, work: Path, env: dict[str, str]) -> bool:
    mutate, must_fail, must_pass = CASES[name]
    root = work / name
    copy_repo(root)
    if mutate:
        mutate(root)
    proc = subprocess.run([sys.executable, "scripts/no-std/check.py"], cwd=root, env=env,
                          capture_output=True, text=True)
    summary_path = root / "target" / "ci-logs" / "no-std" / "summary.json"
    steps, details = {}, {}
    if summary_path.exists():
        data = json.loads(summary_path.read_text())["steps"]
        steps = {k: v["result"] for k, v in data.items()}
        details = {k: v["details"] for k, v in data.items()}
    failed = {k for k, v in steps.items() if v == "failed"}
    expect_exit_ok = not must_fail
    ok = (proc.returncode == 0) == expect_exit_ok
    ok = ok and must_fail <= failed and not (must_pass & failed)
    ok = ok and all(steps.get(s) == "passed" for s in must_pass)
    if "NS-2" in must_fail:
        # The link must fail because of the missing global allocator, not for
        # an unrelated reason.
        ok = ok and any("links the alloc crate" in d for d in details.get("NS-2", []))
    print(f"[{name}] exit={proc.returncode} failed_steps={sorted(failed)} "
          f"expected_failed={sorted(must_fail)} expected_passed={sorted(must_pass)} "
          f"-> {'ok' if ok else 'UNEXPECTED'}", flush=True)
    for step in sorted(must_fail):
        for d in details.get(step, []):
            if d.startswith("FAIL"):
                print(f"    {step} {d.splitlines()[0]}", flush=True)
    if not ok:
        print(proc.stdout[-4000:] + proc.stderr[-2000:])
    return ok


def main() -> int:
    names = sys.argv[1:] or list(CASES)
    unknown = [n for n in names if n not in CASES]
    if unknown:
        print(f"selftest.py: unknown case(s) {unknown}; known: {list(CASES)}", file=sys.stderr)
        return 2
    with tempfile.TemporaryDirectory(prefix="kd-no-std-selftest-") as tmp:
        work = Path(tmp)
        env = dict(os.environ)
        # One target directory for the cargo builds of all cases (reuses the
        # registry dependencies of the host tools). The link probe has its own.
        env["CARGO_TARGET_DIR"] = str(work / "cargo-target")
        results = {n: run_case(n, work, env) for n in names}
    print("\n| case | result |\n|---|---|")
    for n, ok in results.items():
        print(f"| {n} | {'as expected' if ok else 'UNEXPECTED'} |")
    return 0 if all(results.values()) else 1


if __name__ == "__main__":
    sys.exit(main())
