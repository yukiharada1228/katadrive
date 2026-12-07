#!/usr/bin/env python3
"""Check that every external GitHub Action is pinned to a commit SHA.

Issue E26-02 (SEC-01, OPS-01). Rule from AGENTS.md §6: external actions are
pinned to a full commit SHA, not a tag or branch, and the version is written
in a comment.

For every `uses:` in the scanned files:
  * `./path`                         local action / reusable workflow: allowed
  * `docker://image@sha256:<64 hex>` allowed; a docker image without a digest fails
  * `owner/repo[/path]@<40 hex>`     allowed if a version comment is present,
                                     either at the end of the line
                                     (`# v4.2.2`) or in the comment lines just
                                     above the line or its step
                                     (`# actions/checkout v4.2.2`)
  * anything else (tag, branch, short SHA, missing ref) fails

Usage:
  scripts/security/check_action_pins.py              # .github/workflows and .github/actions
  scripts/security/check_action_pins.py FILE...      # given files only
Exit code: 0 when every reference is pinned, 1 otherwise, 2 on usage error.
"""

from __future__ import annotations

import re
import sys
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]

USES = re.compile(r"""^\s*(?:-\s+)?uses:\s*(?P<q>["']?)(?P<ref>[^\s"'#]+)(?P=q)\s*(?:#\s*(?P<comment>.*))?$""")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")
DOCKER_DIGEST = re.compile(r"^docker://[^@\s]+@sha256:[0-9a-f]{64}$")
VERSION = re.compile(r"\bv?\d+(?:\.\d+)*\b")
COMMENT_LINE = re.compile(r"^\s*#\s*(?P<text>.*)$")


@dataclass(frozen=True)
class Problem:
    path: str
    line: int
    ref: str
    message: str

    def __str__(self) -> str:
        return f"{self.path}:{self.line}: {self.ref}: {self.message}"


STEP_START = re.compile(r"^\s*-\s")


def comments_above(lines: list[str], i: int) -> list[str]:
    """Comment lines directly above the `uses:` line, or above its step.

    `- name: ...` may precede `uses:` inside the same step, so when line i is
    not the start of a list item, the comments directly above the start of
    the step (the nearest `- ` line above) are used as well.
    """
    def block_above(j: int) -> list[str]:
        out: list[str] = []
        while j > 0:
            c = COMMENT_LINE.match(lines[j - 1])
            if not c:
                break
            out.append(c.group("text"))
            j -= 1
        return out

    found = block_above(i)
    if not STEP_START.match(lines[i]):
        j = i - 1
        while j >= 0 and not STEP_START.match(lines[j]) and not COMMENT_LINE.match(lines[j]):
            j -= 1
        if j >= 0 and STEP_START.match(lines[j]):
            found += block_above(j)
    return found


def check_text(text: str, path: str) -> tuple[int, list[Problem]]:
    """Return (number of `uses:` references, problems) for one file."""
    problems: list[Problem] = []
    count = 0
    lines = text.splitlines()
    for i, line in enumerate(lines):
        m = USES.match(line)
        if not m:
            continue
        count += 1
        ref = m.group("ref")
        lineno = i + 1
        if ref.startswith("./"):
            continue
        if ref.startswith("docker://"):
            if not DOCKER_DIGEST.match(ref):
                problems.append(Problem(path, lineno, ref, "docker image is not pinned by @sha256 digest"))
            continue
        name, sep, version_ref = ref.partition("@")
        if not sep or not version_ref:
            problems.append(Problem(path, lineno, ref, "no ref; pin to a full commit SHA"))
            continue
        if not FULL_SHA.match(version_ref):
            problems.append(
                Problem(path, lineno, ref, "ref is not a full 40-character commit SHA (tag/branch/short SHA)")
            )
            continue
        trailing = m.group("comment") or ""
        owner = name.split("/")[0]
        has_version = bool(VERSION.search(trailing)) or any(
            owner in c and VERSION.search(c) for c in comments_above(lines, i)
        )
        if not has_version:
            problems.append(
                Problem(path, lineno, ref,
                        "pinned, but the version is not written in a comment "
                        f"(add '# v<version>' or '# {name} v<version>' above)")
            )
    return count, problems


def default_files() -> list[Path]:
    files: list[Path] = []
    for d in (ROOT / ".github" / "workflows", ROOT / ".github" / "actions"):
        if d.is_dir():
            files += sorted(p for p in d.rglob("*") if p.suffix in (".yml", ".yaml"))
    return files


def main(argv: list[str]) -> int:
    if argv and argv[0] in ("-h", "--help"):
        print(__doc__)
        return 0
    files = [Path(a) for a in argv] if argv else default_files()
    if not files:
        print("check_action_pins: no workflow files found", file=sys.stderr)
        return 2
    total = 0
    problems: list[Problem] = []
    for f in files:
        try:
            text = f.read_text(encoding="utf-8")
        except OSError as e:
            print(f"check_action_pins: cannot read {f}: {e}", file=sys.stderr)
            return 2
        try:
            shown = str(f.resolve().relative_to(ROOT))
        except ValueError:
            shown = str(f)
        n, p = check_text(text, shown)
        total += n
        problems += p
    for p in problems:
        print(p)
    print(f"check_action_pins: {len(files)} file(s), {total} `uses:` reference(s), "
          f"{len(problems)} problem(s)")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
