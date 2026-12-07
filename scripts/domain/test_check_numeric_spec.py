"""Self-tests of check_numeric_spec.py (E07-03): one positive case and the
negative cases the checker must reject.

Run: python3 -m unittest discover -s scripts/domain -p 'test_*.py' -v
"""

from __future__ import annotations

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_numeric_spec as c  # noqa: E402

REPO = Path(__file__).resolve().parents[2]

SPEC = """# numeric spec (fixture)

| ID | 演算 | 場所 | 型・単位 | 方針 | 失敗 | 丸め | 境界値テスト |
|---|---|---|---|---|---|---|---|
| NUM-01 | add | `examples/cabin-lighting/domain/src/value.rs` | u8 | checked | Err | なし | `num_01_add` |
| NUM-02 | cmp | `examples/cabin-lighting/app/src/time.rs` | ms | comparison | - | なし | `num_02_cmp` |
"""

VALUE_OK = """pub fn f(a: u8) -> Option<u8> {
    // NUM-01: checked
    a.checked_add(1)
}
"""

TIME_OK = """pub fn g(a: u64, b: u64) -> bool {
    // NUM-02: comparison only
    a >= b
}
"""

TESTS = {
    "examples/cabin-lighting/domain/tests/t.rs": "#[test]\nfn num_01_add() {}\n",
    "examples/cabin-lighting/app/tests/t.rs": "#[test]\nfn num_02_cmp() {}\n",
}


def make_root(tmp: Path, value: str = VALUE_OK, time: str = TIME_OK, spec: str = SPEC) -> Path:
    files = {
        "docs/domain/numeric-spec.md": spec,
        "examples/cabin-lighting/domain/src/value.rs": value,
        "examples/cabin-lighting/app/src/time.rs": time,
        **TESTS,
    }
    for rel, text in files.items():
        p = tmp / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, encoding="utf-8")
    return tmp


class CheckNumericSpecTest(unittest.TestCase):
    def run_check(self, **kw: str) -> list[str]:
        with tempfile.TemporaryDirectory() as d:
            errors, _ = c.check(make_root(Path(d), **kw))
            return errors

    def assert_rejected(self, needle: str, **kw: str) -> None:
        errors = self.run_check(**kw)
        self.assertTrue(any(needle in e for e in errors), f"expected {needle!r} in {errors}")

    def test_repository_passes(self) -> None:
        errors, notes = c.check(REPO)
        self.assertEqual(errors, [], notes)

    def test_fixture_passes(self) -> None:
        self.assertEqual(self.run_check(), [])

    def test_untagged_checked_call(self) -> None:
        self.assert_rejected("without a NUM-xx tag", value="pub fn f(a: u8) -> Option<u8> {\n    a.checked_add(1)\n}\n// NUM-01\n")

    def test_untagged_narrowing(self) -> None:
        self.assert_rejected(
            "without a NUM-xx tag",
            value=VALUE_OK + "pub fn h(a: u32) -> Option<u8> {\n    u8::try_from(a).ok()\n}\n",
        )

    def test_wrapping_is_forbidden_even_when_tagged(self) -> None:
        self.assert_rejected("forbidden", value="pub fn f(a: u8) -> u8 {\n    // NUM-01\n    a.wrapping_add(1)\n}\n")

    def test_wrapping_type_is_forbidden(self) -> None:
        self.assert_rejected("forbidden", value=VALUE_OK + "pub type W = core::num::Wrapping<u8>;\n")

    def test_unknown_tag(self) -> None:
        self.assert_rejected("not a row", value=VALUE_OK.replace("NUM-01", "NUM-99") + "// NUM-01\n")

    def test_policy_mismatch(self) -> None:
        self.assert_rejected(
            "whose policy is checked",
            value="pub fn f(a: u8) -> u8 {\n    // NUM-01\n    a.saturating_add(1)\n}\n",
        )

    def test_untagged_expect(self) -> None:
        self.assert_rejected(
            "without a NUM-xx tag",
            value=VALUE_OK
            + '#[expect(clippy::arithmetic_side_effects, reason = "x")]\npub fn h(a: u8) -> u8 {\n    a + 1\n}\n',
        )

    def test_row_without_code_tag(self) -> None:
        self.assert_rejected("has no NUM-01 tag", value="pub fn f() {}\n")

    def test_missing_boundary_test(self) -> None:
        self.assert_rejected("num_01_missing", spec=SPEC.replace("`num_01_add`", "`num_01_missing`"))

    def test_unknown_policy(self) -> None:
        self.assert_rejected("has policy", spec=SPEC.replace("| checked |", "| wrapping |"))

    def test_empty_table(self) -> None:
        self.assert_rejected("no NUM-xx rows", spec="# empty\n")


if __name__ == "__main__":
    unittest.main()
