#!/usr/bin/env python3
"""no_std / no-allocator check of the target-side crates (Issue E10-01, CORE-01).

Builds the target-side crates of the workspace for the selected MCU target
(ADR-0006: thumbv7em-none-eabihf, Cortex-M4F) and checks that they need
neither `std` nor `alloc`. Every step runs even if an earlier one failed, so
a negative example shows every step that catches it.

Steps (IDs are used by selftest.sh and in the evidence):
  NS-1 target-build  `cargo build -p <crate> --target T --locked` (dev and
                     release) for every member with `target` = any/mcu.
  NS-2 link          link scripts/no-std/link-probe (a bare-metal executable
                     with no `#[global_allocator]`) against those crates, dev
                     and release. rustc refuses to link a graph that contains
                     the `alloc` crate without a global allocator.
  NS-3 source        lib.rs is `#![no_std]`; src/ names neither
                     `extern crate alloc|std` nor `alloc::` / `std::` paths.
  NS-4 dep-features  the normal/build dependency tree for T (of each crate and
                     of the link probe) has no `std` or `alloc` feature
                     (ADR-0005 HS-4). Dev-dependencies are excluded: they are
                     not part of a target artifact (they are listed separately).
  NS-5 features      `domain` / `application` crates declare no features
                     (ADR-0005 §7); every feature combination of every
                     workspace member builds (target crates for T, host crates
                     with `cargo check` on the host).

Outputs (dependency lists with the repository path replaced by `<repo>`):
  <out>/<crate>.deps.tree.txt       normal+build dependency graph for T
  <out>/<crate>.deps.features.txt   same, with enabled features
  <out>/<crate>.with-dev.tree.txt   graph including dev-dependencies (host
                                    tests only; not in the target artifact)
  <out>/kd-no-std-link-probe.*      the graph actually linked (probe)
  <out>/summary.json                step results, toolchain, crate lists

Usage: python3 scripts/no-std/check.py [--out DIR]   (default target/ci-logs/no-std)
Exit code: 0 only if every step passed.
"""

from __future__ import annotations

import argparse
import itertools
import json
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
TARGET = "thumbv7em-none-eabihf"
PROBE_DIR = ROOT / "scripts" / "no-std" / "link-probe"
PROBE_NAME = "kd-no-std-link-probe"
TARGET_SIDE = {"any", "mcu"}
NO_FEATURE_LAYERS = {"domain", "application"}
# Full powerset up to this many features; above it: none, default, each, all.
POWERSET_LIMIT = 4
SOURCE_PATTERN = re.compile(r"\bextern\s+crate\s+(alloc|std)\b|\b(alloc|std)::")


def sanitize(text: str) -> str:
    return text.replace(str(ROOT), "<repo>")


def run(cmd: list[str], cwd: Path = ROOT) -> subprocess.CompletedProcess[str]:
    print(sanitize("$ " + " ".join(cmd)), flush=True)
    proc = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    out = sanitize(proc.stdout + proc.stderr)
    if proc.returncode != 0:
        print(out.rstrip(), flush=True)
        print(f"  -> exit code {proc.returncode}", flush=True)
    return proc


class Steps:
    def __init__(self) -> None:
        self.results: dict[str, dict] = {}

    def record(self, step: str, ok: bool, detail: str) -> None:
        entry = self.results.setdefault(step, {"result": "passed", "details": []})
        entry["details"].append(("ok: " if ok else "FAIL: ") + sanitize(detail))
        if not ok:
            entry["result"] = "failed"
            print(f"[{step}] FAIL: {sanitize(detail)}", flush=True)


def metadata() -> list[dict]:
    proc = run(["cargo", "metadata", "--format-version", "1", "--no-deps", "--locked"])
    if proc.returncode != 0:
        raise SystemExit("check.py: cargo metadata failed")
    data = json.loads(proc.stdout)
    members = set(data["workspace_members"])
    return [p for p in data["packages"] if p["id"] in members]


def kd(pkg: dict) -> dict:
    return (pkg.get("metadata") or {}).get("katadrive") or {}


def feature_combos(features: dict) -> list[list[str]]:
    names = sorted(f for f in features if f != "default")
    combos: list[list[str]] = []
    if len(names) <= POWERSET_LIMIT:
        for k in range(len(names) + 1):
            combos.extend(list(c) for c in itertools.combinations(names, k))
    else:
        combos = [[]] + [[n] for n in names] + [names]
    if "default" in features:
        combos.append(["default"])
    return combos


def ensure_target() -> None:
    proc = subprocess.run(["rustup", "target", "list", "--installed"],
                          cwd=ROOT, capture_output=True, text=True)
    if proc.returncode == 0 and TARGET not in proc.stdout.split():
        run(["rustup", "target", "add", TARGET])


def tree(args: list[str], cwd: Path = ROOT) -> tuple[bool, str]:
    proc = run(["cargo", "tree", "--target", TARGET, *args], cwd=cwd)
    return proc.returncode == 0, sanitize(proc.stdout)


def has_std_or_alloc_feature(features_text: str) -> list[str]:
    return [line for line in features_text.splitlines()
            if re.search(r'feature "(std|alloc)"', line)]


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", default="target/ci-logs/no-std")
    args = parser.parse_args()
    out = (ROOT / args.out) if not Path(args.out).is_absolute() else Path(args.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)

    ensure_target()
    steps = Steps()
    packages = metadata()
    target_crates = [p for p in packages if kd(p).get("target") in TARGET_SIDE]
    names = [p["name"] for p in target_crates]
    if not names:
        steps.record("NS-1", False, "no workspace member declares target = any/mcu")

    # NS-1: target build (dev and release).
    for profile in ([], ["--release"]):
        sel = [x for n in names for x in ("-p", n)]
        proc = run(["cargo", "build", *sel, "--target", TARGET, "--locked", *profile])
        steps.record("NS-1", proc.returncode == 0,
                     f"cargo build {' '.join(sel)} --target {TARGET} --locked {' '.join(profile)}".strip())

    # NS-2: link without a global allocator. The probe is its own workspace;
    # its lock file is seeded from the root Cargo.lock (git-ignored copy) so
    # the versions are those checked by --locked in NS-1.
    probe_deps = set(tomllib.loads((PROBE_DIR / "Cargo.toml").read_text())
                     .get("dependencies", {}))
    if probe_deps != set(names):
        steps.record("NS-2", False,
                     f"link-probe/Cargo.toml depends on {sorted(probe_deps)}, "
                     f"target-side crates are {sorted(names)}: update the probe")
    shutil.copyfile(ROOT / "Cargo.lock", PROBE_DIR / "Cargo.lock")
    probe_manifest = str(PROBE_DIR / "Cargo.toml")
    probe_target_dir = str(ROOT / "target" / "no-std-probe")
    for profile in ([], ["--release"]):
        proc = run(["cargo", "build", "--manifest-path", probe_manifest, "--target", TARGET,
                    "--target-dir", probe_target_dir, *profile])
        detail = f"link {PROBE_NAME} without #[global_allocator] {' '.join(profile)}".strip()
        if "no global memory allocator" in proc.stderr:
            detail += ": the graph links the alloc crate"
        steps.record("NS-2", proc.returncode == 0, detail)
    # The probe is outside the root workspace, so the workspace fmt / clippy
    # checks do not cover it.
    proc = run(["rustfmt", "--check", "--edition", "2024",
                str(PROBE_DIR / "src" / "main.rs")])
    steps.record("NS-2", proc.returncode == 0, "rustfmt --check of the link probe")
    proc = run(["cargo", "clippy", "--manifest-path", probe_manifest, "--target", TARGET,
                "--target-dir", probe_target_dir, "--", "-D", "warnings"])
    steps.record("NS-2", proc.returncode == 0, "cargo clippy -D warnings of the link probe")

    # NS-3: sources.
    for p in target_crates:
        src = Path(p["manifest_path"]).parent / "src"
        lib = src / "lib.rs"
        if not lib.exists() or not re.search(r"^#!\[no_std\]", lib.read_text(), re.M):
            steps.record("NS-3", False, f"{p['name']}: src/lib.rs is not #![no_std]")
        else:
            steps.record("NS-3", True, f"{p['name']}: #![no_std]")
        hits = []
        for f in sorted(src.rglob("*.rs")):
            for i, line in enumerate(f.read_text().splitlines(), 1):
                code = line.split("//", 1)[0]
                if SOURCE_PATTERN.search(code):
                    hits.append(f"{f.relative_to(ROOT)}:{i}: {line.strip()}")
        steps.record("NS-3", not hits,
                     f"{p['name']}: alloc/std in src/" + ("".join("\n  " + h for h in hits)
                                                          if hits else ": none"))

    # NS-4: dependency trees and their features (saved as evidence).
    summary_deps: dict[str, list[str]] = {}
    graphs = [(n, ["-p", n, "--locked"], ROOT) for n in names]
    graphs.append((PROBE_NAME, ["--manifest-path", probe_manifest], ROOT))
    for name, sel, cwd in graphs:
        ok1, t = tree([*sel, "-e", "normal,build"], cwd)
        ok2, f = tree([*sel, "-e", "normal,build,features", "--prefix", "none"], cwd)
        ok3, lst = tree([*sel, "-e", "normal,build", "--prefix", "none", "--format", "{p}"], cwd)
        (out / f"{name}.deps.tree.txt").write_text(t)
        (out / f"{name}.deps.features.txt").write_text(f)
        if name != PROBE_NAME:
            _, dev = tree([*sel, "-e", "normal,build,dev"], cwd)
            (out / f"{name}.with-dev.tree.txt").write_text(dev)
        summary_deps[name] = sorted({re.sub(r" \(\*\)$", "", ln).strip()
                                     for ln in lst.splitlines() if ln.strip()})
        bad = has_std_or_alloc_feature(f)
        steps.record("NS-4", ok1 and ok2 and ok3 and not bad,
                     f"{name}: std/alloc features in the target tree"
                     + ("".join("\n  " + b for b in bad) if bad else ": none"))

    # NS-5: features.
    for p in packages:
        layer = kd(p).get("layer")
        if layer in NO_FEATURE_LAYERS and p["features"]:
            steps.record("NS-5", False,
                         f"{p['name']} (layer {layer}) declares features "
                         f"{sorted(p['features'])} (ADR-0005 §7 allows none)")
        for combo in feature_combos(p["features"]):
            feat = ["--features", ",".join(combo)] if combo else []
            if kd(p).get("target") in TARGET_SIDE:
                cmd = ["cargo", "build", "-p", p["name"], "--target", TARGET,
                       "--locked", "--no-default-features", *feat]
            else:
                cmd = ["cargo", "check", "-p", p["name"], "--locked",
                       "--no-default-features", *feat]
            proc = run(cmd)
            steps.record("NS-5", proc.returncode == 0, " ".join(cmd[1:]))

    versions = [subprocess.run([t, "--version"], cwd=ROOT, capture_output=True,
                               text=True).stdout.strip() for t in ("rustc", "cargo")]
    overall = all(s["result"] == "passed" for s in steps.results.values())
    summary = {
        "check": "no-std",
        "issue": "E10-01",
        "requirement_ids": ["CORE-01"],
        "target": TARGET,
        "rustflags": "from .cargo/config.toml [target.thumbv7em-none-eabihf]",
        "tools": versions,
        "target_side_crates": names,
        "dependencies_normal_build": summary_deps,
        "steps": steps.results,
        "result": "passed" if overall else "failed",
    }
    (out / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n")

    print("\n| step | result |\n|---|---|")
    for sid in ("NS-1", "NS-2", "NS-3", "NS-4", "NS-5"):
        print(f"| {sid} | {steps.results.get(sid, {'result': 'not_run'})['result']} |")
    print(f"\noutputs: {out.relative_to(ROOT) if out.is_relative_to(ROOT) else out}")
    return 0 if overall else 1


if __name__ == "__main__":
    sys.exit(main())
