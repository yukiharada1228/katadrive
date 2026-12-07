#!/usr/bin/env python3
"""Forbidden dependency check of the KataDrive workspace (Issue E09-03).

Requirement IDs: ARCH-01, CORE-04, CORE-01. Implements the rules of
ADR-0004 §3 (DR-00 to DR-10), ADR-0005 §5 (HS-1 to HS-5) and §8.8 (GT-*,
warnings only), and ADR-0007 §4 (HO-1, HO-3, HO-5). The rules, what they can
and cannot detect, and the exception procedure are documented in
docs/development/dependency-rules.md.

Only existing tools are used: `cargo metadata`, `cargo tree` and regular
expressions over the source text (no own static analyser; E09-03 Non-goals).

Result:
  * any error finding (not covered by a valid exception) -> failed (exit 1)
  * an invalid or expired exception record             -> failed (exit 1)
  * cargo could not produce the metadata or the tree   -> not_run (exit 2)
  * warnings (GT-*, NAME-*, unused exceptions) are printed and do not fail

Usage (from anywhere inside the repository):
  scripts/deps/check_deps.py                    # check the repository
  scripts/deps/check_deps.py --root DIR         # check another copy (self-test)
  scripts/deps/check_deps.py --no-locked        # allow cargo to update Cargo.lock
  scripts/deps/check_deps.py --json PATH        # also write the findings as JSON
"""

from __future__ import annotations

import argparse
import datetime as dt
import fnmatch
import json
import re
import subprocess
import sys
import tomllib
from dataclasses import asdict, dataclass, field
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
EXCEPTIONS_REL = Path("docs/development/dependency-exceptions.toml")
ALLOWLIST_REL = Path("docs/development/dependency-allowlist.toml")

EXIT_PASSED = 0
EXIT_FAILED = 1
EXIT_NOT_RUN = 2

MCU_TARGET = "thumbv7em-none-eabihf"  # ADR-0006

LAYERS = ("domain", "application", "adapter", "composition", "host-tool", "test-support")
TARGETS = ("any", "host", "mcu")
TARGET_SIDE = ("domain", "application", "adapter", "composition")
INNER = ("domain", "application")

# Crate names reserved by ADR-0005 §2 (C1-C6) and §3. A member outside this
# set is reported as GT-crate (gate G1) for the reviewer.
KNOWN_CRATES = frozenset(
    {
        "kd-lighting-domain",
        "kd-lighting-app",
        "kd-lighting-host",
        "kd-graph",
        "kd-impact",
        "kd-harness",
        "kd-lighting-ffi",
        "kd-lighting-mcu",
        "kd-lighting-adapter-host",
        "kd-generate",
        "kd-trace",
        "kd-cli",
    }
)

# ADR-0004 DR-03: package names that must not appear in the (transitive)
# dependencies of `domain` and `application` crates.
DENY_GLOBS = (
    "embedded-hal*",
    "embassy-*",
    "rtic*",
    "cortex-m*",
    "stm32*",
    "*-pac",
    "*-hal",
    "critical-section",
    "defmt*",
    "log",
    "tracing*",
    "rand*",
    "getrandom",
    "chrono",
    "time",
    "libc",
    "autosar-data*",
    "tokio*",
)

# ADR-0004 DR-05: phrases forbidden in `src/` of `domain` and `application`
# crates (comments are removed before matching).
SOURCE_PATTERNS = (
    ("std::", re.compile(r"\bstd::")),
    ("alloc::", re.compile(r"\balloc::")),
    ("extern crate std/alloc", re.compile(r"\bextern\s+crate\s+(std|alloc)\b")),
    ("unsafe", re.compile(r"\bunsafe\b")),
    ("static mut", re.compile(r"\bstatic\s+mut\b")),
    ("thread_local!", re.compile(r"\bthread_local!")),
    ("Atomic*", re.compile(r"\bAtomic[A-Z]\w*")),
    ("UnsafeCell", re.compile(r"\bUnsafeCell\b")),
    ("print!/println!/eprint!/eprintln!/dbg!", re.compile(r"\b(e?print(ln)?|dbg)!")),
    ('extern "C"', re.compile(r'\bextern\s+"C"')),
    ("no_mangle", re.compile(r"\bno_mangle\b")),
    ("Rte_", re.compile(r"\bRte_\w*")),
    ("log::/defmt::/tracing::", re.compile(r"\b(log|defmt|tracing)::")),
    ("Instant", re.compile(r"\bInstant\b")),
    ("SystemTime", re.compile(r"\bSystemTime\b")),
    ("#[cfg(test)] in src/", re.compile(r"#\[cfg\(\s*test\s*\)\]")),
)

NO_STD_LINE = re.compile(r"^\s*#!\[\s*no_std\s*\]\s*$")
COND_NO_STD = re.compile(r"#!\[\s*cfg_attr\s*\(.*\bno_std\b")
FORBID_UNSAFE = re.compile(r"#!\[\s*forbid\s*\([^)]*\bunsafe_code\b")
# ADR-0007 HO-5: generated/ artefacts must not enter the target build.
GENERATED_REF = re.compile(r"(include(_str|_bytes)?!|#\[\s*path\b).*generated/")

# ADR-0005 §8.8 detections (warnings).
GT_MACRO = re.compile(r"\bmacro_rules!")
GT_SUPERTRAIT = re.compile(r"\btrait\s+\w+\s*(<[^>]*>)?\s*:(?!:)")
GT_BLANKET = re.compile(r"\bimpl\s*<\s*(\w+)\b[^>]*>\s*[\w:<>, ]+?\s+for\s+&?\s*\1\b")
GT_DYN = re.compile(r"\bdyn\b")
GT_TRAIT = re.compile(r"\btrait\s+\w+")

# ADR-0004 DR-10.
C_RTE_INCLUDE = re.compile(r'#\s*include\s*"Rte_')
C_RTE_CALL = re.compile(r"\bRte_[A-Z]\w*\s*\(")
C_INCLUDE = re.compile(r"#\s*include\s*([<\"][^>\"]+[>\"])")
C_PUBLIC_ALLOWED = ("<stdint.h>", "<stddef.h>", "<stdbool.h>")

# ADR-0005 §6: role name -> layer for example crates.
ROLE_LAYER = (
    (re.compile(r"^kd-[a-z0-9]+-domain$"), "domain"),
    (re.compile(r"^kd-[a-z0-9]+-app$"), "application"),
    (re.compile(r"^kd-[a-z0-9]+-adapter-[a-z0-9-]+$"), "adapter"),
    (re.compile(r"^kd-[a-z0-9]+-(host|mcu|ffi)$"), "composition"),
)

# Rules that may not be waived. HS-*: ADR-0005 §5 ("例外は認めない");
# DR-00: without a valid declaration no other rule can be applied.
# DR-08: its violations are reported as HS-1 (DR-08(a)) and HS-3 (DR-08(b)),
# never under the ID DR-08, so a DR-08 record could never match anything.
NON_EXCEPTABLE = frozenset({"DR-00", "DR-08", "HS-1", "HS-2", "HS-3", "HS-4", "HS-5"})
EXCEPTABLE = frozenset(
    {
        "DR-01",
        "DR-02",
        "DR-03",
        "DR-04",
        "DR-05",
        "DR-06",
        "DR-07",
        "DR-09",
        "DR-10",
        "HO-1",
        "HO-5",
    }
)
MAX_EXCEPTION_DAYS = 90
REQUIRED_EXCEPTION_FIELDS = (
    "crate",
    "rule",
    "match",
    "reason",
    "decided_by",
    "recorded",
    "expires",
    "tracking",
)

# Scanned for HS-5 (KataDrive workspace only; benchmarks/ are separate workspaces).
HS5_DIRS = (".github/workflows", "scripts", "tools", "examples")
HS5_SUFFIXES = (".yml", ".yaml", ".sh", ".mk")
SKIP_DIRS = frozenset({"target", ".git", "__pycache__", "node_modules"})


class CargoError(RuntimeError):
    """cargo failed; the check is reported as not_run."""


@dataclass
class Finding:
    rule: str
    crate: str
    detail: str
    severity: str = "error"  # error | warning
    path: str = ""
    excepted_by: str = ""

    def line(self) -> str:
        where = f" [{self.path}]" if self.path else ""
        tag = "EXCEPTED" if self.excepted_by else self.severity.upper()
        extra = f" (exception: {self.excepted_by})" if self.excepted_by else ""
        return f"{tag} {self.rule} {self.crate}: {self.detail}{where}{extra}"


@dataclass
class Package:
    name: str
    dir: Path
    rel: str
    layer: str | None
    target: str | None
    deps: list[dict]
    targets: list[dict]
    features: dict

    @property
    def lib_src(self) -> Path | None:
        for t in self.targets:
            if "lib" in t["kind"] or "rlib" in t["kind"]:
                return Path(t["src_path"])
        return None

    def target_kinds(self) -> set[str]:
        return {k for t in self.targets for k in t["kind"]}


@dataclass
class Exception_:
    crate: str
    rule: str
    match: str
    reason: str
    decided_by: str
    recorded: dt.date
    expires: dt.date
    tracking: str
    used: bool = field(default=False)

    def label(self) -> str:
        return f"{self.rule}/{self.crate}/{self.match!r}, tracking {self.tracking}, expires {self.expires}"


# --------------------------------------------------------------------------
# cargo


def run_cargo(root: Path, args: list[str], locked: bool) -> str:
    cmd = ["cargo", *args, "--manifest-path", str(root / "Cargo.toml")]
    if locked:
        cmd.append("--locked")
    try:
        proc = subprocess.run(cmd, cwd=root, capture_output=True, text=True, check=False)
    except FileNotFoundError as e:
        raise CargoError(f"cargo not found: {e}") from e
    if proc.returncode != 0:
        raise CargoError(f"`{' '.join(cmd)}` failed ({proc.returncode}):\n{proc.stderr.strip()}")
    return proc.stdout


def load_packages(root: Path, locked: bool) -> list[Package]:
    meta = json.loads(run_cargo(root, ["metadata", "--format-version", "1", "--no-deps"], locked))
    members = set(meta["workspace_members"])
    pkgs = []
    for p in meta["packages"]:
        if p["id"] not in members:
            continue
        kd = (p.get("metadata") or {}).get("katadrive") or {}
        d = Path(p["manifest_path"]).parent
        pkgs.append(
            Package(
                name=p["name"],
                dir=d,
                rel=d.relative_to(root).as_posix() if d.is_relative_to(root) else str(d),
                layer=kd.get("layer"),
                target=kd.get("target"),
                deps=p["dependencies"],
                targets=p["targets"],
                features=p.get("features") or {},
            )
        )
    return sorted(pkgs, key=lambda p: p.name)


def tree_names(root: Path, crate: str, target: str, edges: str, locked: bool) -> list[str]:
    out = run_cargo(
        root,
        ["tree", "-p", crate, "--target", target, "-e", edges, "--prefix", "none", "--format", "{p}"],
        locked,
    )
    names = []
    for line in out.splitlines():
        line = line.strip()
        if line:
            names.append(line.split()[0])
    return names


def tree_features(root: Path, crate: str, locked: bool) -> list[str]:
    # `normal,build,features`: dev-dependencies (host test crates such as
    # trybuild) are not part of the target build and are left out on purpose.
    out = run_cargo(
        root,
        ["tree", "-p", crate, "--target", MCU_TARGET, "-e", "normal,build,features", "--prefix", "none"],
        locked,
    )
    return [ln.strip() for ln in out.splitlines() if ln.strip()]


# --------------------------------------------------------------------------
# source text


def strip_comments(text: str) -> list[str]:
    """Return the lines of `text` with Rust/C comments blanked out.

    String and char literals are kept (a phrase inside a string literal is a
    false positive by design; see dependency-rules.md §5). Line numbers are
    preserved.
    """
    out: list[str] = []
    depth = 0  # block comment nesting (Rust allows nesting)
    in_str = False  # string literals may span lines
    for raw in text.splitlines():
        buf = []
        i = 0
        while i < len(raw):
            c = raw[i]
            nxt = raw[i + 1] if i + 1 < len(raw) else ""
            if depth:
                if c == "/" and nxt == "*":
                    depth += 1
                    i += 2
                elif c == "*" and nxt == "/":
                    depth -= 1
                    i += 2
                else:
                    i += 1
                continue
            if in_str:
                buf.append(c)
                if c == "\\" and nxt:
                    buf.append(nxt)
                    i += 2
                    continue
                if c == '"':
                    in_str = False
                i += 1
                continue
            if c == "/" and nxt == "/":
                break
            if c == "/" and nxt == "*":
                depth = 1
                i += 2
                continue
            if c == "'":
                # char literal ('x', '\n', '"'); a lifetime ('a) is kept as is.
                end = raw.find("'", i + 3 if nxt == "\\" else i + 1)
                if end != -1 and (end == i + 2 or (nxt == "\\" and end <= i + 12)):
                    buf.append(raw[i : end + 1])
                    i = end + 1
                    continue
            if c == '"':
                in_str = True
            buf.append(c)
            i += 1
        out.append("".join(buf))
    return out


def rust_files(d: Path) -> list[Path]:
    if not d.is_dir():
        return []
    return sorted(p for p in d.rglob("*.rs") if not (SKIP_DIRS & set(p.parts)))


def scan(path: Path, pattern: re.Pattern) -> list[tuple[int, str]]:
    hits = []
    try:
        lines = strip_comments(path.read_text(encoding="utf-8", errors="replace"))
    except OSError:
        return hits
    for no, line in enumerate(lines, 1):
        if pattern.search(line):
            hits.append((no, line.strip()))
    return hits


# --------------------------------------------------------------------------
# rules


def is_host_tool(p: Package, root: Path) -> bool:
    return p.layer == "host-tool" or p.dir.is_relative_to(root / "tools")


def dep_kind(d: dict) -> str:
    return d.get("kind") or "normal"


def check_declarations(pkgs: list[Package], root: Path) -> list[Finding]:
    f = []
    for p in pkgs:
        if p.layer not in LAYERS:
            f.append(Finding("DR-00", p.name, f"layer = {p.layer!r} is missing or not one of {', '.join(LAYERS)}"))
        if p.target not in TARGETS:
            f.append(Finding("DR-00", p.name, f"target = {p.target!r} is missing or not one of {', '.join(TARGETS)}"))
        if p.layer in INNER and p.target != "any":
            f.append(Finding("DR-00", p.name, f"layer {p.layer} must declare target = \"any\" (found {p.target!r})"))
        in_tools = p.dir.is_relative_to(root / "tools")
        if in_tools and (p.layer != "host-tool" or p.target != "host"):
            f.append(Finding("HO-1", p.name, f"crate under tools/ must declare layer = \"host-tool\", target = \"host\" (found {p.layer!r}, {p.target!r})"))
        if p.layer == "host-tool" and not in_tools:
            f.append(Finding("NAME-PATH", p.name, f"host-tool crate outside tools/ ({p.rel})", "warning"))
        if p.layer == "host-tool" and p.target not in (None, "host"):
            f.append(Finding("HO-1", p.name, f"host-tool crate must declare target = \"host\" (found {p.target!r})"))
        for rx, expected in ROLE_LAYER:
            if rx.match(p.name) and p.layer != expected:
                f.append(Finding("NAME-LAYER", p.name, f"name suggests layer {expected!r} but {p.layer!r} is declared (the declaration is authoritative)", "warning"))
        if p.name not in KNOWN_CRATES:
            f.append(Finding("GT-crate", p.name, "crate not listed in ADR-0005 §2/§3; check the gate record (G1)", "warning"))
        if "proc-macro" in p.target_kinds():
            f.append(Finding("GT-procmacro", p.name, "proc-macro crate; check the gate record (G2)", "warning"))
    return f


def check_cargo_deps(pkgs: list[Package], root: Path, allow: dict[str, set[str]]) -> list[Finding]:
    f = []
    by_name = {p.name: p for p in pkgs}
    host_tools = {p.name for p in pkgs if is_host_tool(p, root)}
    for p in pkgs:
        for d in p.deps:
            name, kind = d["name"], dep_kind(d)
            q = by_name.get(name)
            ql = q.layer if q else None
            desc = f"depends on `{name}` ({kind}{', optional' if d.get('optional') else ''})"
            normal_or_build = kind in ("normal", "build")
            # DR-01 / DR-02: allow-lists.
            if normal_or_build and p.layer == "domain":
                if not (ql == "domain" or name in allow["domain"]):
                    f.append(Finding("DR-01", p.name, desc + "; allowed: domain crates and the allow-list"))
            if normal_or_build and p.layer == "application":
                if not (ql in INNER or name in allow["application"]):
                    f.append(Finding("DR-02", p.name, desc + "; allowed: domain/application crates and the allow-list"))
            # DR-03 direct (transitive below).
            if normal_or_build and p.layer in INNER:
                for g in DENY_GLOBS:
                    if fnmatch.fnmatchcase(name, g):
                        f.append(Finding("DR-03", p.name, desc + f"; matches forbidden pattern `{g}`"))
                        break
            # DR-06 adapter.
            if normal_or_build and p.layer == "adapter":
                if ql in ("composition", "host-tool") or name in host_tools:
                    f.append(Finding("DR-06", p.name, desc + f" (layer {ql})"))
                if p.target == "mcu" and q is not None and q.target == "host":
                    f.append(Finding("DR-06", p.name, desc + " (mcu crate on a host crate)"))
            # DR-07 composition is a leaf.
            if normal_or_build and ql == "composition":
                f.append(Finding("DR-07", p.name, desc + "; composition crates must not be depended on"))
            # DR-08(a) / HS-1: nobody but host tools depends on a host tool (all kinds).
            if not is_host_tool(p, root) and name in host_tools:
                f.append(Finding("HS-1", p.name, desc + "; host tools must not be dependencies of non-host-tool crates (DR-08(a))"))
            # HS-2 / HO-3: host tools read target-side sources as files.
            if is_host_tool(p, root) and ql in TARGET_SIDE:
                f.append(Finding("HS-2", p.name, desc + f" (layer {ql}); host tools read sources as files"))
            # DR-09 dev-dependencies of inner layers.
            if kind == "dev" and p.layer in INNER:
                if ql in ("adapter", "composition", "host-tool") or name in host_tools:
                    f.append(Finding("DR-09", p.name, desc + f" (layer {ql})"))
    return f


def check_trees(pkgs: list[Package], root: Path, locked: bool) -> list[Finding]:
    f = []
    host_tools = {p.name for p in pkgs if is_host_tool(p, root)}
    for p in pkgs:
        if p.layer in INNER:
            seen = set()
            for name in tree_names(root, p.name, "all", "normal,build", locked)[1:]:
                for g in DENY_GLOBS:
                    if fnmatch.fnmatchcase(name, g) and name not in seen:
                        seen.add(name)
                        f.append(Finding("DR-03", p.name, f"`{name}` in the dependency tree (cargo tree --target all) matches `{g}`"))
        if p.layer in TARGET_SIDE and p.target in ("any", "mcu"):
            for name in sorted(set(tree_names(root, p.name, MCU_TARGET, "normal,build", locked)[1:])):
                if name in host_tools:
                    f.append(Finding("HS-3", p.name, f"host tool `{name}` in the {MCU_TARGET} dependency tree"))
            hits = sorted({ln for ln in tree_features(root, p.name, locked) if re.search(r'feature "(std|alloc)"', ln)})
            for ln in hits:
                f.append(Finding("HS-4", p.name, f"`{ln}` enabled in the {MCU_TARGET} dependency tree"))
    return f


def check_inner_sources(pkgs: list[Package]) -> list[Finding]:
    f = []
    for p in pkgs:
        if p.layer not in INNER:
            continue
        lib = p.lib_src
        # DR-04
        if lib is None or not lib.exists():
            f.append(Finding("DR-04", p.name, "no library target"))
        else:
            lines = strip_comments(lib.read_text(encoding="utf-8", errors="replace"))
            if not any(NO_STD_LINE.match(ln) for ln in lines):
                cond = any(COND_NO_STD.search(ln) for ln in lines)
                why = "conditional no_std (cfg_attr)" if cond else "missing"
                f.append(Finding("DR-04", p.name, f"unconditional `#![no_std]` {why} in the library root", path=rel(lib, p)))
            if not any(FORBID_UNSAFE.search(ln) for ln in lines):
                f.append(Finding("DR-04", p.name, "`#![forbid(unsafe_code)]` missing in the library root", path=rel(lib, p)))
        for feat in ("std", "alloc"):
            if feat in p.features:
                f.append(Finding("DR-04", p.name, f"feature `{feat}` declared"))
        others = sorted(k for k in p.features if k not in ("std", "alloc"))
        if others:
            f.append(Finding("GT-feature", p.name, f"features {others}; check the gate record (G5)", "warning"))
        kinds = p.target_kinds()
        if "custom-build" in kinds:
            f.append(Finding("DR-04", p.name, "build script (build.rs) present"))
        if "bin" in kinds:
            f.append(Finding("DR-04", p.name, "bin target present"))
        # DR-05 and GT-* in src/
        for src in rust_files(p.dir / "src"):
            for label, rx in SOURCE_PATTERNS:
                for no, text in scan(src, rx):
                    f.append(Finding("DR-05", p.name, f"`{label}`: {text}", path=f"{rel(src, p)}:{no}"))
            for rule, rx, layers in (
                ("GT-supertrait", GT_SUPERTRAIT, INNER),
                ("GT-blanket", GT_BLANKET, INNER),
                ("GT-dyn", GT_DYN, INNER),
                ("GT-trait", GT_TRAIT, ("domain",)),
            ):
                if p.layer in layers:
                    for no, text in scan(src, rx):
                        f.append(Finding(rule, p.name, f"{text}; check the gate record (G3)", "warning", f"{rel(src, p)}:{no}"))
    return f


def check_target_side_sources(pkgs: list[Package]) -> list[Finding]:
    f = []
    for p in pkgs:
        if p.layer not in TARGET_SIDE:
            continue
        files = rust_files(p.dir / "src")
        build_rs = p.dir / "build.rs"
        if build_rs.exists():
            files.append(build_rs)
            f.append(Finding("GT-build", p.name, "build script present; check the gate record (G7)", "warning"))
        for src in files:
            for no, text in scan(src, GENERATED_REF):
                f.append(Finding("HO-5", p.name, f"refers to generated/: {text}", path=f"{rel(src, p)}:{no}"))
            if src.name != "build.rs":
                for no, text in scan(src, GT_MACRO):
                    f.append(Finding("GT-macro", p.name, f"{text}; check the gate record (G2)", "warning", f"{rel(src, p)}:{no}"))
        if build_rs.exists():
            for no, text in scan(build_rs, re.compile(r"generated/")):
                f.append(Finding("HO-5", p.name, f"build script refers to generated/: {text}", path=f"build.rs:{no}"))
    return f


def check_c_sources(pkgs: list[Package], root: Path) -> list[Finding]:
    f = []
    shim_dirs = [p.dir / "c" / "shim" for p in pkgs if p.layer == "adapter"]
    for base in ("examples", "tools"):
        d = root / base
        if not d.is_dir():
            continue
        for path in sorted(d.rglob("*")):
            if path.suffix not in (".c", ".h") or SKIP_DIRS & set(path.parts):
                continue
            relp = path.relative_to(root).as_posix()
            in_shim = any(path.is_relative_to(s) for s in shim_dirs)
            lines = strip_comments(path.read_text(encoding="utf-8", errors="replace"))
            for no, ln in enumerate(lines, 1):
                if not in_shim and (C_RTE_INCLUDE.search(ln) or C_RTE_CALL.search(ln)):
                    f.append(Finding("DR-10", "(C sources)", f"RTE include/call outside an adapter crate's c/shim/: {ln.strip()}", path=f"{relp}:{no}"))
                if base == "examples" and path.suffix == ".h" and path.parent.name == "include":
                    m = C_INCLUDE.search(ln)
                    if m and m.group(1) not in C_PUBLIC_ALLOWED:
                        f.append(Finding("DR-10", "(C sources)", f"public header includes {m.group(1)}; only {', '.join(C_PUBLIC_ALLOWED)} are allowed", path=f"{relp}:{no}"))
    return f


def check_workspace_target_commands(root: Path) -> list[Finding]:
    """HS-5: no `--workspace` together with the MCU target on one command line."""
    f = []
    for base in HS5_DIRS:
        d = root / base
        if not d.is_dir():
            continue
        for path in sorted(d.rglob("*")):
            if not path.is_file() or SKIP_DIRS & set(path.parts):
                continue
            if path.suffix not in HS5_SUFFIXES and path.name != "Makefile":
                continue
            relp = path.relative_to(root).as_posix()
            for no, ln in enumerate(path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
                code = ln.split("#", 1)[0] if path.suffix in (".sh", ".yml", ".yaml") else ln
                if "--workspace" not in code:
                    continue
                if "thumbv" in code:
                    f.append(Finding("HS-5", "(commands)", f"`--workspace` with an MCU target: {ln.strip()}", path=f"{relp}:{no}"))
                elif "--target" in code:
                    f.append(Finding("HS-5", "(commands)", f"`--workspace` with `--target` (check that it is not the MCU target): {ln.strip()}", "warning", f"{relp}:{no}"))
    return f


def rel(path: Path, p: Package) -> str:
    try:
        return f"{p.rel}/{path.relative_to(p.dir).as_posix()}"
    except ValueError:
        return str(path)


# --------------------------------------------------------------------------
# allow-list and exceptions


def load_allowlist(path: Path) -> tuple[dict[str, set[str]], list[str]]:
    allow: dict[str, set[str]] = {"domain": set(), "application": set()}
    if not path.exists():
        return allow, [f"{path}: allow-list file not found"]
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        return allow, [f"{path}: invalid TOML: {e}"]
    errors = []
    for layer in allow:
        entries = data.get(layer, [])
        if not isinstance(entries, list):
            errors.append(f"{path}: `{layer}` must be an array of tables")
            continue
        for i, e in enumerate(entries):
            missing = [k for k in ("crate", "reason", "ag03", "tracking") if not e.get(k)]
            if missing:
                errors.append(f"{path}: {layer}[{i}] misses {', '.join(missing)}")
                continue
            allow[layer].add(e["crate"])
    return allow, errors


def load_exceptions(path: Path, today: dt.date) -> tuple[list[Exception_], list[str]]:
    if not path.exists():
        return [], [f"{path}: exception file not found"]
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        return [], [f"{path}: invalid TOML: {e}"]
    raw = data.get("exception", [])
    if not isinstance(raw, list):
        return [], [f"{path}: `exception` must be an array of tables"]
    records, errors = [], []
    for i, r in enumerate(raw):
        where = f"{path}: exception[{i}]"
        missing = [k for k in REQUIRED_EXCEPTION_FIELDS if r.get(k) in (None, "")]
        if missing:
            errors.append(f"{where}: missing {', '.join(missing)}")
            continue
        if r["rule"] in NON_EXCEPTABLE:
            why = " (reported as HS-1/HS-3)" if r["rule"] == "DR-08" else ""
            errors.append(f"{where}: rule {r['rule']} cannot be waived{why} (dependency-rules.md §7)")
            continue
        if r["rule"] not in EXCEPTABLE:
            errors.append(f"{where}: unknown rule {r['rule']!r}")
            continue
        if not isinstance(r["recorded"], dt.date) or not isinstance(r["expires"], dt.date):
            errors.append(f"{where}: recorded/expires must be TOML dates")
            continue
        if r["expires"] < today:
            errors.append(f"{where}: expired on {r['expires']}")
            continue
        if r["recorded"] > today:
            errors.append(f"{where}: recorded {r['recorded']} is in the future")
            continue
        if (r["expires"] - r["recorded"]).days > MAX_EXCEPTION_DAYS:
            errors.append(f"{where}: valid for more than {MAX_EXCEPTION_DAYS} days")
            continue
        records.append(
            Exception_(
                crate=r["crate"],
                rule=r["rule"],
                match=r["match"],
                reason=r["reason"],
                decided_by=r["decided_by"],
                recorded=r["recorded"],
                expires=r["expires"],
                tracking=r["tracking"],
            )
        )
    return records, errors


def apply_exceptions(findings: list[Finding], records: list[Exception_]) -> None:
    for fd in findings:
        if fd.severity != "error":
            continue
        for r in records:
            if r.rule == fd.rule and r.crate == fd.crate and r.match in (fd.detail + " " + fd.path):
                fd.excepted_by = r.label()
                r.used = True
                break


# --------------------------------------------------------------------------
# main


def run(root: Path, locked: bool, today: dt.date, exceptions: Path, allowlist: Path) -> tuple[list[Finding], list[str]]:
    """Return (findings, configuration errors). Raises CargoError."""
    allow, errors = load_allowlist(allowlist)
    records, ex_errors = load_exceptions(exceptions, today)
    errors += ex_errors
    pkgs = load_packages(root, locked)
    findings = check_declarations(pkgs, root)
    findings += check_cargo_deps(pkgs, root, allow)
    findings += check_trees(pkgs, root, locked)
    findings += check_inner_sources(pkgs)
    findings += check_target_side_sources(pkgs)
    findings += check_c_sources(pkgs, root)
    findings += check_workspace_target_commands(root)
    apply_exceptions(findings, records)
    for r in records:
        if not r.used:
            findings.append(Finding("EXCEPTION-UNUSED", r.crate, f"exception {r.label()} matched nothing; remove it", "warning"))
    return findings, errors


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("--root", type=Path, default=REPO_ROOT, help="workspace root (default: this repository)")
    ap.add_argument("--exceptions", type=Path, help=f"exception records (default: <root>/{EXCEPTIONS_REL})")
    ap.add_argument("--allowlist", type=Path, help=f"allow-list (default: <root>/{ALLOWLIST_REL})")
    ap.add_argument("--no-locked", action="store_true", help="do not pass --locked to cargo")
    ap.add_argument("--today", type=dt.date.fromisoformat, default=None, help="date for expiry checks (YYYY-MM-DD)")
    ap.add_argument("--json", type=Path, help="write the findings as JSON to this path")
    args = ap.parse_args(argv)

    root = args.root.resolve()
    today = args.today or dt.datetime.now(dt.timezone.utc).date()
    exceptions = args.exceptions or root / EXCEPTIONS_REL
    allowlist = args.allowlist or root / ALLOWLIST_REL
    print(f"check_deps: root={root} locked={not args.no_locked} today={today}")
    try:
        findings, errors = run(root, not args.no_locked, today, exceptions, allowlist)
    except CargoError as e:
        print(f"check_deps: not_run: {e}", file=sys.stderr)
        return EXIT_NOT_RUN

    order = {"error": 0, "warning": 1}
    findings.sort(key=lambda x: (bool(x.excepted_by), order[x.severity], x.rule, x.crate, x.path, x.detail))
    for e in errors:
        print(f"ERROR CONFIG {e}")
    for fd in findings:
        print(fd.line())
    n_err = sum(1 for x in findings if x.severity == "error" and not x.excepted_by)
    n_exc = sum(1 for x in findings if x.excepted_by)
    n_warn = sum(1 for x in findings if x.severity == "warning")
    rules = sorted({x.rule for x in findings if x.severity == "error" and not x.excepted_by})
    print(f"check_deps: errors={n_err} config_errors={len(errors)} excepted={n_exc} warnings={n_warn} rules={','.join(rules) or '-'}")
    if args.json:
        args.json.parent.mkdir(parents=True, exist_ok=True)
        args.json.write_text(
            json.dumps({"errors": errors, "findings": [asdict(x) for x in findings]}, ensure_ascii=False, indent=2) + "\n",
            encoding="utf-8",
        )
    if n_err or errors:
        print("check_deps: failed")
        return EXIT_FAILED
    print("check_deps: passed")
    return EXIT_PASSED


if __name__ == "__main__":
    sys.exit(main())
