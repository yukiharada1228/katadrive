#!/usr/bin/env python3
"""Check object files for dynamic memory and writable static data (Issue E05-02).

Baseline A must not use dynamic memory or global mutable state. This script
reads the symbol tables of compiled object files with `nm` and fails when an
object

  * references a dynamic-memory function (malloc family), or
  * defines a symbol in a writable data section (initialised data, BSS,
    common). This covers global variables and function-local `static`
    variables; `static const` tables are placed in read-only sections and
    are allowed.

Mach-O (macOS) objects are read with `nm -m` so that the section name is
known; ELF objects with plain `nm` symbol types. The check sees only symbols
that the compiler emits; see benchmarks/c/README.md section 5 for limits.

Usage: check_objects.py [--nm NM] [--expect-fail] OBJECT...
"""

from __future__ import annotations

import argparse
import platform
import re
import subprocess
import sys

HEAP_FUNCTIONS = {
    "malloc",
    "calloc",
    "realloc",
    "reallocf",
    "free",
    "aligned_alloc",
    "posix_memalign",
    "memalign",
    "valloc",
    "pvalloc",
    "strdup",
    "strndup",
    "asprintf",
    "vasprintf",
    "getline",
    "getdelim",
}

# ELF / generic nm types of writable data: data, BSS, common, small data/BSS.
WRITABLE_TYPES = set("bBdDCgGsS")

MACHO_LINE = re.compile(r"^\s*(?:[0-9a-fA-F]+\s+)?\((?P<section>[^)]*)\)\s+(?P<rest>.*)$")


def strip_underscore(name: str) -> str:
    return name[1:] if name.startswith("_") else name


def check_macho(nm: str, obj: str) -> list[str]:
    out = subprocess.run([nm, "-m", obj], check=True, capture_output=True, text=True).stdout
    problems: list[str] = []
    for line in out.splitlines():
        m = MACHO_LINE.match(line)
        if not m:
            continue
        section = m.group("section")
        name = strip_underscore(m.group("rest").split()[-1])
        if section == "undefined":
            if name in HEAP_FUNCTIONS:
                problems.append(f"{obj}: references dynamic memory function {name}")
            continue
        seg, _, sect = section.partition(",")
        if seg == "__DATA" and sect != "__const":
            problems.append(f"{obj}: writable data symbol {name} in ({section})")
        elif section in {"__DATA,__common", "common"}:
            problems.append(f"{obj}: common symbol {name}")
    return problems


def check_elf(nm: str, obj: str) -> list[str]:
    out = subprocess.run([nm, obj], check=True, capture_output=True, text=True).stdout
    problems: list[str] = []
    for line in out.splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[0] == "U":
            if strip_underscore(parts[1]) in HEAP_FUNCTIONS or parts[1] in HEAP_FUNCTIONS:
                problems.append(f"{obj}: references dynamic memory function {parts[1]}")
        elif len(parts) == 3 and parts[1] in WRITABLE_TYPES:
            problems.append(f"{obj}: writable data symbol {parts[2]} (nm type {parts[1]})")
    return problems


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--nm", default="nm")
    parser.add_argument("--expect-fail", action="store_true", help="succeed only if a problem is found (negative test)")
    parser.add_argument("objects", nargs="+")
    args = parser.parse_args()

    macho = platform.system() == "Darwin"
    problems: list[str] = []
    for obj in args.objects:
        problems += check_macho(args.nm, obj) if macho else check_elf(args.nm, obj)

    for p in problems:
        print(p)
    if args.expect_fail:
        if problems:
            print(f"ok   negative case detected ({len(problems)} problem(s))")
            return 0
        print("NEGATIVE CASE NOT DETECTED: " + " ".join(args.objects))
        return 1
    if problems:
        return 1
    print(f"ok   {len(args.objects)} object(s): no malloc family, no writable data symbols ({'Mach-O' if macho else 'ELF'})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
