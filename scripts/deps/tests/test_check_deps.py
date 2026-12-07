"""Self-test of scripts/deps/check_deps.py (Issue E09-03; ARCH-01, CORE-04, CORE-01).

Unit tests cover the text helpers and the exception records. The integration
tests copy the workspace (Cargo.toml, Cargo.lock, rust-toolchain.toml,
examples/, tools/, .github/workflows/) into a temporary directory, apply one
negative change, and run the checker on the copy. Each negative case must make
the checker exit with 1 and report the expected rule IDs; the unchanged copy
must pass. These are the negative cases of the acceptance criteria of E09-03
(docs/development/dependency-rules.md §8).

Run: python3 -m unittest discover -s scripts/deps/tests -v
"""

from __future__ import annotations

import datetime as dt
import io
import re
import shutil
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[2]
sys.path.insert(0, str(HERE.parent))

import check_deps as cd  # noqa: E402

TODAY = dt.date(2026, 12, 7)
DOMAIN = "examples/cabin-lighting/domain"
APP = "examples/cabin-lighting/app"
COPY_FILES = ("Cargo.toml", "Cargo.lock", "rust-toolchain.toml")
COPY_DIRS = ("examples", "tools", ".github/workflows", "docs/development")
IGNORE = shutil.ignore_patterns("target", "__pycache__", ".DS_Store")


class TextHelpers(unittest.TestCase):
    def test_comments_are_removed(self):
        src = 'let a = 1; // std::time\n/* Instant\n still */ let b = "x"; //! doc\n/// SystemTime\n'
        lines = cd.strip_comments(src)
        self.assertEqual(len(lines), 4)
        self.assertNotIn("std::", lines[0])
        self.assertNotIn("Instant", "".join(lines))
        self.assertIn('let b = "x";', lines[2])
        self.assertNotIn("SystemTime", lines[3])

    def test_string_with_slashes_and_char_literal(self):
        lines = cd.strip_comments("let u = \"http://x\"; let q = '\"'; let r = std::f(); // c\n")
        self.assertIn("http://x", lines[0])
        self.assertIn("std::f()", lines[0])
        self.assertNotIn("// c", lines[0])

    def test_unsafe_code_lint_name_is_not_unsafe(self):
        pat = dict(cd.SOURCE_PATTERNS)["unsafe"]
        self.assertIsNone(pat.search("#![forbid(unsafe_code)]"))
        self.assertIsNotNone(pat.search("unsafe { x }"))

    def test_gate_patterns(self):
        self.assertIsNotNone(cd.GT_SUPERTRAIT.search("pub trait Port: Copy {"))
        self.assertIsNone(cd.GT_SUPERTRAIT.search("pub trait Port {"))
        self.assertIsNotNone(cd.GT_BLANKET.search("impl<T: Copy> Port for T {"))
        self.assertIsNone(cd.GT_BLANKET.search("impl<T> Port for Wrapper<T> {"))


class ExceptionRecords(unittest.TestCase):
    def _load(self, body: str):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "ex.toml"
            p.write_text(body, encoding="utf-8")
            return cd.load_exceptions(p, TODAY)

    BASE = (
        'crate = "kd-lighting-domain"\nrule = "DR-01"\nmatch = "heapless"\nreason = "r"\n'
        'decided_by = "owner"\ntracking = "#80"\n'
    )

    def test_valid(self):
        recs, errs = self._load("[[exception]]\n" + self.BASE + "recorded = 2026-12-01\nexpires = 2027-01-01\n")
        self.assertEqual(errs, [])
        self.assertEqual(len(recs), 1)

    def test_expired(self):
        _, errs = self._load("[[exception]]\n" + self.BASE + "recorded = 2026-10-01\nexpires = 2026-12-06\n")
        self.assertTrue(any("expired" in e for e in errs), errs)

    def test_too_long(self):
        _, errs = self._load("[[exception]]\n" + self.BASE + "recorded = 2026-12-01\nexpires = 2027-12-01\n")
        self.assertTrue(any("more than" in e for e in errs), errs)

    def test_missing_match(self):
        body = self.BASE.replace('match = "heapless"\n', "")
        _, errs = self._load("[[exception]]\n" + body + "recorded = 2026-12-01\nexpires = 2027-01-01\n")
        self.assertTrue(any("match" in e for e in errs), errs)

    def test_hs_rules_cannot_be_waived(self):
        body = self.BASE.replace('rule = "DR-01"', 'rule = "HS-1"')
        _, errs = self._load("[[exception]]\n" + body + "recorded = 2026-12-01\nexpires = 2027-01-01\n")
        self.assertTrue(any("cannot be waived" in e for e in errs), errs)

    def test_dr08_cannot_be_waived(self):
        # DR-08 findings are reported as HS-1/HS-3, so a DR-08 record is rejected
        # instead of being accepted and never matching.
        body = self.BASE.replace('rule = "DR-01"', 'rule = "DR-08"')
        recs, errs = self._load("[[exception]]\n" + body + "recorded = 2026-12-01\nexpires = 2027-01-01\n")
        self.assertEqual(recs, [])
        self.assertTrue(any("DR-08 cannot be waived" in e for e in errs), errs)


def add_dep(manifest: Path, section: str, line: str) -> None:
    text = manifest.read_text(encoding="utf-8")
    header = f"[{section}]"
    if re.search(rf"^\[{re.escape(section)}\]\s*$", text, re.M):
        text = re.sub(rf"^\[{re.escape(section)}\]\s*$", f"{header}\n{line}", text, count=1, flags=re.M)
    else:
        text = text.rstrip("\n") + f"\n\n{header}\n{line}\n"
    manifest.write_text(text, encoding="utf-8")


@unittest.skipIf(shutil.which("cargo") is None, "cargo not available")
class NegativeCases(unittest.TestCase):
    """Each case: one change to a fresh copy of the workspace."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory(prefix="kd-deps-")
        self.root = Path(self._tmp.name)
        for f in COPY_FILES:
            shutil.copy2(REPO / f, self.root / f)
        for d in COPY_DIRS:
            if (REPO / d).is_dir():
                shutil.copytree(REPO / d, self.root / d, ignore=IGNORE)

    def tearDown(self):
        self._tmp.cleanup()

    def check(self) -> tuple[int, str, set[str]]:
        buf = io.StringIO()
        with redirect_stdout(buf):
            code = cd.main(["--root", str(self.root), "--no-locked", "--today", TODAY.isoformat()])
        out = buf.getvalue()
        rules = {m.group(1) for m in re.finditer(r"^ERROR (\S+) ", out, re.M)}
        return code, out, rules

    def assert_fails_with(self, expected: set[str]):
        code, out, rules = self.check()
        self.assertEqual(code, cd.EXIT_FAILED, out)
        self.assertTrue(expected <= rules, f"expected {expected} in {rules}\n{out}")
        return out

    # positive -------------------------------------------------------------

    def test_p0_unchanged_workspace_passes(self):
        code, out, _ = self.check()
        self.assertEqual(code, cd.EXIT_PASSED, out)

    # AC1: domain gains a std dependency ---------------------------------

    def test_n1a_domain_uses_std_time(self):
        lib = self.root / DOMAIN / "src/lib.rs"
        lib.write_text(
            lib.read_text(encoding="utf-8")
            + "\nextern crate std;\n/// probe\npub fn now() -> std::time::Instant { std::time::Instant::now() }\n",
            encoding="utf-8",
        )
        out = self.assert_fails_with({"DR-05"})
        for phrase in ("`std::`", "`extern crate std/alloc`", "`Instant`"):
            self.assertIn(phrase, out)

    def test_n1b_domain_conditional_no_std_with_std_feature(self):
        lib = self.root / DOMAIN / "src/lib.rs"
        lib.write_text(
            lib.read_text(encoding="utf-8").replace("#![no_std]", '#![cfg_attr(not(feature = "std"), no_std)]'),
            encoding="utf-8",
        )
        add_dep(self.root / DOMAIN / "Cargo.toml", "features", "std = []")
        out = self.assert_fails_with({"DR-04"})
        self.assertIn("conditional no_std", out)
        self.assertIn("feature `std` declared", out)

    def test_n1c_domain_depends_on_crate_with_std_feature(self):
        add_dep(self.root / DOMAIN / "Cargo.toml", "dependencies", 'unicode-normalization = "0.1.26"')
        out = self.assert_fails_with({"DR-01", "HS-4"})
        self.assertIn('unicode-normalization feature "std"', out)

    # AC2: domain refers to a platform crate -----------------------------

    def test_n2a_domain_depends_on_platform_crate(self):
        add_dep(self.root / DOMAIN / "Cargo.toml", "dependencies", 'kd-lighting-host = { path = "../host" }')
        self.assert_fails_with({"DR-01", "DR-07"})

    def test_n2b_application_depends_on_platform_crate(self):
        add_dep(self.root / APP / "Cargo.toml", "dependencies", 'kd-lighting-host = { path = "../host" }')
        self.assert_fails_with({"DR-02", "DR-07"})

    def test_n2c_domain_dev_depends_on_platform_crate(self):
        add_dep(self.root / DOMAIN / "Cargo.toml", "dev-dependencies", 'kd-lighting-host = { path = "../host" }')
        self.assert_fails_with({"DR-09"})

    def test_n2d_domain_depends_on_hal_crate_name(self):
        # A local stand-in named like a HAL crate (not the real embedded-hal).
        stub = self.root / DOMAIN / "../stub-hal"
        (stub / "src").mkdir(parents=True)
        (stub / "Cargo.toml").write_text(
            '[package]\nname = "embedded-hal"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n',
            encoding="utf-8",
        )
        (stub / "src/lib.rs").write_text("#![no_std]\n", encoding="utf-8")
        add_dep(self.root / DOMAIN / "Cargo.toml", "dependencies", 'embedded-hal = { path = "../stub-hal" }')
        self.assert_fails_with({"DR-01", "DR-03"})

    # AC3: a host tool crate in the dependencies of a target crate -------

    def test_n3a_domain_depends_on_host_tool(self):
        add_dep(self.root / DOMAIN / "Cargo.toml", "dependencies", 'kd-graph = { path = "../../../tools/graph" }')
        self.assert_fails_with({"DR-01", "HS-1", "HS-3", "HS-4"})

    def test_n3b_application_dev_depends_on_host_tool(self):
        add_dep(self.root / APP / "Cargo.toml", "dev-dependencies", 'kd-harness = { path = "../../../tools/harness" }')
        self.assert_fails_with({"HS-1", "DR-09"})

    def test_n3c_composition_build_depends_on_host_tool(self):
        add_dep(
            self.root / "examples/cabin-lighting/host/Cargo.toml",
            "build-dependencies",
            'kd-impact = { path = "../../../tools/impact" }',
        )
        self.assert_fails_with({"HS-1"})

    def test_n3d_host_tool_depends_on_domain(self):
        add_dep(
            self.root / "tools/impact/Cargo.toml",
            "dependencies",
            'kd-lighting-domain = { path = "../../examples/cabin-lighting/domain" }',
        )
        self.assert_fails_with({"HS-2"})

    def test_n3e_workspace_build_for_mcu_target(self):
        wf = self.root / ".github/workflows/ci-probe.yml"
        wf.write_text("jobs:\n  x:\n    steps:\n      - run: cargo build --workspace --target thumbv7em-none-eabihf\n")
        self.assert_fails_with({"HS-5"})

    def test_n6_rte_call_outside_shim(self):
        c = self.root / DOMAIN / "c/probe.c"
        c.parent.mkdir(parents=True)
        c.write_text('#include "Rte_Lighting.h"\nvoid f(void) { (void)Rte_Write_Lamp(1u); }\n', encoding="utf-8")
        out = self.assert_fails_with({"DR-10"})
        self.assertIn("probe.c:1", out)
        self.assertIn("probe.c:2", out)

    # declarations and exceptions -----------------------------------------

    def test_n4_missing_layer_declaration(self):
        m = self.root / APP / "Cargo.toml"
        m.write_text(m.read_text(encoding="utf-8").replace('layer = "application"', 'layer = "core"'))
        self.assert_fails_with({"DR-00"})

    def test_n5_exception_waives_only_the_matching_finding(self):
        add_dep(self.root / DOMAIN / "Cargo.toml", "dependencies", 'unicode-normalization = "0.1.26"')
        ex = self.root / "docs/development/dependency-exceptions.toml"
        ex.write_text(
            "[[exception]]\n"
            'crate = "kd-lighting-domain"\nrule = "DR-01"\nmatch = "unicode-normalization"\n'
            'reason = "self-test"\ndecided_by = "selftest"\nrecorded = 2026-12-07\n'
            'expires = 2027-01-07\ntracking = "#80"\n',
            encoding="utf-8",
        )
        code, out, rules = self.check()
        self.assertEqual(code, cd.EXIT_FAILED, out)
        self.assertNotIn("DR-01", rules)  # waived
        self.assertIn("HS-4", rules)  # not waivable, still fails
        self.assertIn("EXCEPTED DR-01", out)


if __name__ == "__main__":
    unittest.main()
