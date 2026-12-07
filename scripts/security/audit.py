#!/usr/bin/env python3
"""Advisory check of a Cargo.lock with cargo-audit (Issue E26-02; SEC-01, OPS-01).

Runs `cargo audit` against the RustSec advisory database and decides the
result from its JSON report:

  * any vulnerability            -> failed (exit 1)
  * any `unsound` warning        -> failed (exit 1)
  * other warnings (unmaintained, yanked, ...) are printed but do not fail;
    they are reviewed by the procedure in docs/security/dependency-management.md
  * an invalid or expired exception record -> failed (exit 1)
  * cargo-audit missing or no usable report -> not_run (exit 2), never passed

Exceptions (accepted advisories) are recorded in
docs/security/advisory-exceptions.toml and passed to cargo-audit as
`--ignore <ID>`; each record has an expiry date so that it is re-evaluated.

Usage (from anywhere inside the repository):
  scripts/security/audit.py                        # audit ./Cargo.lock
  scripts/security/audit.py --lockfile PATH        # audit another lockfile
  scripts/security/audit.py --no-fetch             # use the local DB copy
  scripts/security/audit.py --check-exceptions     # only validate the records

Log: target/ci-logs/security-audit.log (git-ignored), unless --log is given.
"""

from __future__ import annotations

import argparse
import datetime as dt
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_EXCEPTIONS = ROOT / "docs" / "security" / "advisory-exceptions.toml"
DEFAULT_LOG = ROOT / "target" / "ci-logs" / "security-audit.log"

# Longest accepted lifetime of one exception record (re-evaluate at expiry).
MAX_EXCEPTION_DAYS = 90
# Warning kinds of cargo-audit that fail the check.
FAILING_WARNING_KINDS = ("unsound",)

EXIT_PASSED = 0
EXIT_FAILED = 1
EXIT_NOT_RUN = 2

ADVISORY_ID = re.compile(r"^RUSTSEC-\d{4}-\d{4}$")
REQUIRED_FIELDS = ("id", "crate", "reason", "decided_by", "recorded", "expires", "tracking")


@dataclass(frozen=True)
class AdvisoryException:
    id: str
    crate: str
    reason: str
    decided_by: str
    recorded: dt.date
    expires: dt.date
    tracking: str


def load_exceptions(path: Path, today: dt.date) -> tuple[list[AdvisoryException], list[str]]:
    """Parse and validate the exception records. Returns (records, errors)."""
    if not path.exists():
        return [], [f"{path}: exception file not found"]
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as e:
        return [], [f"{path}: invalid TOML: {e}"]

    raw = data.get("exception", [])
    if not isinstance(raw, list):
        return [], [f"{path}: `exception` must be an array of tables ([[exception]])"]

    records: list[AdvisoryException] = []
    errors: list[str] = []
    seen: set[str] = set()
    for i, entry in enumerate(raw, start=1):
        where = f"{path}: exception #{i}"
        missing = [f for f in REQUIRED_FIELDS if f not in entry]
        if missing:
            errors.append(f"{where}: missing fields: {', '.join(missing)}")
            continue
        type_errors = [
            f"{where}: `{f}` must be a non-empty string"
            for f in ("id", "crate", "reason", "decided_by", "tracking")
            if not isinstance(entry[f], str) or not entry[f].strip()
        ] + [
            f"{where}: `{f}` must be a TOML date (YYYY-MM-DD)"
            for f in ("recorded", "expires")
            if not isinstance(entry[f], dt.date) or isinstance(entry[f], dt.datetime)
        ]
        if type_errors:
            errors.extend(type_errors)
            continue
        rec = AdvisoryException(**{f: entry[f] for f in REQUIRED_FIELDS})
        if not ADVISORY_ID.match(rec.id):
            errors.append(f"{where}: id '{rec.id}' is not a RUSTSEC-YYYY-NNNN advisory ID")
        if rec.id in seen:
            errors.append(f"{where}: duplicate id '{rec.id}'")
        seen.add(rec.id)
        if rec.expires < rec.recorded:
            errors.append(f"{where}: {rec.id} expires before it was recorded")
        if (rec.expires - rec.recorded).days > MAX_EXCEPTION_DAYS:
            errors.append(
                f"{where}: {rec.id} is valid for more than {MAX_EXCEPTION_DAYS} days "
                f"({rec.recorded} -> {rec.expires})"
            )
        if rec.expires < today:
            errors.append(
                f"{where}: {rec.id} expired on {rec.expires}; re-evaluate it "
                "(docs/security/dependency-management.md §5)"
            )
        records.append(rec)
    return records, errors


@dataclass(frozen=True)
class Finding:
    kind: str  # "vulnerability" or a cargo-audit warning kind
    advisory: str
    package: str
    version: str
    title: str


def parse_report(report: dict) -> list[Finding]:
    """Extract vulnerabilities and warnings from cargo-audit's JSON report."""
    findings: list[Finding] = []
    for v in report.get("vulnerabilities", {}).get("list", []):
        adv = v.get("advisory") or {}
        pkg = v.get("package") or {}
        findings.append(
            Finding("vulnerability", adv.get("id", "?"), pkg.get("name", "?"),
                    pkg.get("version", "?"), adv.get("title", ""))
        )
    warnings = report.get("warnings", {}) or {}
    for kind, items in warnings.items():
        for w in items or []:
            adv = w.get("advisory") or {}
            pkg = w.get("package") or {}
            findings.append(
                Finding(kind, adv.get("id", "-"), pkg.get("name", "?"),
                        pkg.get("version", "?"), adv.get("title", ""))
            )
    return findings


def is_failing(f: Finding) -> bool:
    return f.kind == "vulnerability" or f.kind in FAILING_WARNING_KINDS


def run(cmd: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)


def advisory_db_commit() -> str:
    db = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo")) / "advisory-db"
    if not db.exists() or shutil.which("git") is None:
        return "unknown"
    p = subprocess.run(["git", "-C", str(db), "rev-parse", "HEAD"], capture_output=True, text=True)
    return p.stdout.strip() if p.returncode == 0 else "unknown"


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--lockfile", type=Path, default=ROOT / "Cargo.lock")
    ap.add_argument("--exceptions", type=Path, default=DEFAULT_EXCEPTIONS)
    ap.add_argument("--log", type=Path, default=DEFAULT_LOG)
    ap.add_argument("--no-fetch", action="store_true", help="do not update the advisory DB")
    ap.add_argument("--check-exceptions", action="store_true",
                    help="only validate the exception records")
    ap.add_argument("--today", type=dt.date.fromisoformat, default=dt.date.today(),
                    help=argparse.SUPPRESS)
    args = ap.parse_args(argv)
    # cargo-audit runs with the repository root as its working directory.
    args.lockfile = args.lockfile.resolve()

    lines: list[str] = []

    def out(msg: str = "") -> None:
        print(msg)
        lines.append(msg)

    def finish(code: int, result: str) -> int:
        out(f"== result: {result}")
        out(f"== exit_code: {code}")
        args.log.parent.mkdir(parents=True, exist_ok=True)
        args.log.write_text("\n".join(lines) + "\n", encoding="utf-8")
        return code

    commit = run(["git", "rev-parse", "HEAD"]).stdout.strip() or "unknown"
    out("== check: security-audit")
    out(f"== commit: {commit}")
    out(f"== date: {dt.datetime.now(dt.timezone.utc).strftime('%Y-%m-%dT%H:%M:%SZ')}")
    out(f"== exceptions: {args.exceptions}")

    exceptions, errors = load_exceptions(args.exceptions, args.today)
    for e in errors:
        out(f"error: {e}")
    out(f"== accepted advisories: {', '.join(r.id for r in exceptions) or 'none'}")
    if errors:
        return finish(EXIT_FAILED, "failed (invalid or expired exception record)")
    if args.check_exceptions:
        return finish(EXIT_PASSED, "passed (exception records only)")

    if not args.lockfile.exists():
        out(f"error: lockfile not found: {args.lockfile}")
        return finish(EXIT_NOT_RUN, "not_run (no lockfile)")
    digest = hashlib.sha256(args.lockfile.read_bytes()).hexdigest()
    out(f"== lockfile: {args.lockfile} (sha256 {digest})")

    if shutil.which("cargo") is None or run(["cargo", "audit", "--version"]).returncode != 0:
        out("error: cargo-audit is not installed (scripts/security/install-cargo-audit.sh)")
        return finish(EXIT_NOT_RUN, "not_run (missing tool: cargo-audit)")
    out(f"== tool: {run(['cargo', 'audit', '--version']).stdout.strip()}")

    cmd = ["cargo", "audit", "--json", "--file", str(args.lockfile)]
    for kind in FAILING_WARNING_KINDS:
        cmd += ["--deny", kind]
    if args.no_fetch:
        cmd.append("--no-fetch")
    for r in exceptions:
        cmd += ["--ignore", r.id]
    out(f"== command: {' '.join(cmd)}")
    proc = run(cmd)
    out(f"== advisory-db commit: {advisory_db_commit()}")
    try:
        report = json.loads(proc.stdout)
    except json.JSONDecodeError:
        out(proc.stderr.strip())
        out(f"error: cargo-audit gave no JSON report (exit code {proc.returncode})")
        return finish(EXIT_NOT_RUN, "not_run (cargo-audit error)")

    db = report.get("database", {})
    out(f"== advisories in DB: {db.get('advisory-count', '?')}, "
        f"dependencies scanned: {report.get('lockfile', {}).get('dependency-count', '?')}")

    findings = parse_report(report)
    failing = [f for f in findings if is_failing(f)]
    out()
    out("| kind | advisory | crate | version | fails | title |")
    out("|---|---|---|---|---|---|")
    for f in findings:
        out(f"| {f.kind} | {f.advisory} | {f.package} | {f.version} | "
            f"{'yes' if is_failing(f) else 'no'} | {f.title} |")
    if not findings:
        out("| (none) | | | | | |")
    out()

    if failing:
        out(f"{len(failing)} failing finding(s). Follow docs/security/dependency-management.md §5.")
        return finish(EXIT_FAILED, "failed")
    if proc.returncode != 0:
        # cargo-audit failed although the report has no failing finding.
        out(proc.stderr.strip())
        return finish(EXIT_NOT_RUN, f"not_run (cargo-audit exit code {proc.returncode})")
    return finish(EXIT_PASSED, "passed")


if __name__ == "__main__":
    sys.exit(main())
