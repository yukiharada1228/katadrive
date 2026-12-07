"""Unit tests for audit.py (Issue E26-02) that need no network or cargo-audit.

The end-to-end negative case (a lockfile with a known-vulnerable crate must
fail) is run by .github/workflows/security-audit-selftest.yml with
cargo-audit installed.
"""

import datetime as dt
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import audit  # noqa: E402

TODAY = dt.date(2026, 12, 7)

VALID = """
[[exception]]
id = "RUSTSEC-2021-0003"
crate = "smallvec@1.6.0"
reason = "test"
decided_by = "reviewer"
recorded = 2026-12-01
expires = 2027-01-31
tracking = "#87"
"""


def load(text: str):
    with tempfile.TemporaryDirectory() as d:
        p = Path(d) / "ex.toml"
        p.write_text(text, encoding="utf-8")
        return audit.load_exceptions(p, TODAY)


class Exceptions(unittest.TestCase):
    def test_repository_file_is_valid(self):
        recs, errs = audit.load_exceptions(audit.DEFAULT_EXCEPTIONS, TODAY)
        self.assertEqual(errs, [])

    def test_empty_file_is_valid(self):
        self.assertEqual(load("# nothing\n"), ([], []))

    def test_valid_record(self):
        recs, errs = load(VALID)
        self.assertEqual(errs, [])
        self.assertEqual([r.id for r in recs], ["RUSTSEC-2021-0003"])

    def test_expired_record_fails(self):
        recs, errs = load(VALID.replace("2027-01-31", "2026-12-06"))
        self.assertEqual(len(errs), 1)
        self.assertIn("expired", errs[0])

    def test_too_long_record_fails(self):
        _, errs = load(VALID.replace("2027-01-31", "2027-06-01"))
        self.assertTrue(any("more than 90 days" in e for e in errs))

    def test_missing_field_fails(self):
        _, errs = load(VALID.replace('decided_by = "reviewer"\n', ""))
        self.assertTrue(any("missing fields: decided_by" in e for e in errs))

    def test_bad_id_fails(self):
        _, errs = load(VALID.replace("RUSTSEC-2021-0003", "CVE-2021-25900"))
        self.assertTrue(any("not a RUSTSEC" in e for e in errs))

    def test_string_date_fails(self):
        _, errs = load(VALID.replace("expires = 2027-01-31", 'expires = "2027-01-31"'))
        self.assertTrue(any("TOML date" in e for e in errs))

    def test_duplicate_fails(self):
        _, errs = load(VALID + VALID)
        self.assertTrue(any("duplicate" in e for e in errs))

    def test_missing_file_fails(self):
        _, errs = audit.load_exceptions(Path("/nonexistent/ex.toml"), TODAY)
        self.assertEqual(len(errs), 1)


REPORT = {
    "database": {"advisory-count": 1},
    "lockfile": {"dependency-count": 3},
    "vulnerabilities": {
        "found": True,
        "count": 1,
        "list": [{
            "advisory": {"id": "RUSTSEC-2021-0003", "title": "Buffer overflow"},
            "package": {"name": "smallvec", "version": "1.6.0"},
        }],
    },
    "warnings": {
        "unmaintained": [{
            "advisory": {"id": "RUSTSEC-0000-0001", "title": "unmaintained"},
            "package": {"name": "a", "version": "1.0.0"},
        }],
        "unsound": [{
            "advisory": {"id": "RUSTSEC-0000-0002", "title": "unsound"},
            "package": {"name": "b", "version": "1.0.0"},
        }],
    },
}


class Report(unittest.TestCase):
    def test_parse_and_classify(self):
        fs = audit.parse_report(REPORT)
        kinds = {f.kind: audit.is_failing(f) for f in fs}
        self.assertEqual(kinds, {"vulnerability": True, "unmaintained": False, "unsound": True})

    def test_empty_report(self):
        self.assertEqual(audit.parse_report({"vulnerabilities": {"list": []}, "warnings": {}}), [])


class Main(unittest.TestCase):
    def test_missing_cargo_audit_is_not_run(self):
        with tempfile.TemporaryDirectory() as d:
            log = Path(d) / "log"
            with mock.patch.object(audit.shutil, "which", return_value=None):
                code = audit.main(["--log", str(log), "--today", "2026-12-07"])
            self.assertEqual(code, audit.EXIT_NOT_RUN)
            self.assertIn("not_run", log.read_text())

    def test_invalid_exception_fails_before_audit(self):
        with tempfile.TemporaryDirectory() as d:
            ex = Path(d) / "ex.toml"
            ex.write_text(VALID.replace("2027-01-31", "2026-12-06"))
            code = audit.main(["--exceptions", str(ex), "--log", str(Path(d) / "log"),
                               "--today", "2026-12-07"])
            self.assertEqual(code, audit.EXIT_FAILED)


if __name__ == "__main__":
    unittest.main()
