"""check_registry.py の正例・負例（Issue E23-01，ADR-0012）．

実行: python3 -m unittest discover -s scripts/registry -p 'test_*.py' -v
"""

from __future__ import annotations

import io
import json
import shutil
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_registry as cr  # noqa: E402

REPO_ROOT = Path(__file__).resolve().parents[2]

SPEC = """# spec

<!-- requirements:begin -->
| 要求ID | 要求 | 検証方法 |
|---|---|---|
| LGT-001.1 | 本文A | 境界値テスト |
| LGT-001.2 | 本文B | レビュー |
<!-- requirements:end -->
"""


def entry(rid: str, statement: str, verification: str, *, version: int = 1, status: str = "active",
          extra: str = "") -> str:
    return f"""  - id: {rid}
    parent: {rid.split('.')[0]}
    version: {version}
    status: {status}
    statement: "{statement}"
    statement_sha256: {cr.statement_sha256(statement)}
    verification:
      text: "{verification}"
      methods: [review]
    source:
      path: docs/spec.md
      section: "8"
      table: requirements
{extra}"""


HEADER = """schema: katadrive.requirements
schema_version: "0.1.0"
document:
  id: demo
  title: demo
  source: docs/spec.md
requirements:
"""

GOOD = HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry("LGT-001.2", "本文B", "レビュー")


class Fixture(unittest.TestCase):
    def setUp(self) -> None:
        self.tmp = tempfile.TemporaryDirectory()
        self.root = Path(self.tmp.name)
        (self.root / "docs/schemas").mkdir(parents=True)
        (self.root / "docs/planning").mkdir(parents=True)
        (self.root / "requirements").mkdir()
        shutil.copy(REPO_ROOT / cr.SCHEMA_PATH, self.root / cr.SCHEMA_PATH)
        (self.root / cr.PLANNING_REQUIREMENTS).write_text(
            json.dumps({"requirements": [{"id": "LGT-001"}, {"id": "LGT-002"}]}), encoding="utf-8")
        self.write_spec(SPEC)
        self.write_reg(GOOD)

    def tearDown(self) -> None:
        self.tmp.cleanup()

    def write_spec(self, text: str) -> None:
        (self.root / "docs/spec.md").write_text(text, encoding="utf-8")

    def write_reg(self, text: str, name: str = "demo") -> None:
        (self.root / f"requirements/{name}.yaml").write_text(text, encoding="utf-8")

    def run_check(self, base: str | None = None) -> tuple[int, list[str], list[str]]:
        try:
            code, res = cr.run(self.root, None, base)
        except cr.InputError as exc:
            return 2, [str(exc)], []
        return code, res.errors, res.review

    def assertFailsWith(self, marker: str, base: str | None = None) -> None:
        code, errors, _ = self.run_check(base)
        self.assertNotEqual(code, 0, "expected failure")
        self.assertTrue(any(marker in e for e in errors), f"'{marker}' not in {errors}")

    def git(self, *args: str) -> None:
        subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True)

    def commit_base(self) -> None:
        self.git("init", "-q")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "add", "-A")
        self.git("-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-q", "-m", "base")


class StandaloneTests(Fixture):
    def test_good_registry_passes(self) -> None:
        self.assertEqual(self.run_check(), (0, [], []))

    def test_duplicate_id_fails(self) -> None:
        self.write_reg(GOOD + entry("LGT-001.1", "本文A", "境界値テスト"))
        self.assertFailsWith("S4")

    def test_duplicate_id_across_files_fails(self) -> None:
        other = HEADER.replace("id: demo", "id: other") + entry("LGT-001.1", "本文A", "境界値テスト")
        self.write_reg(other, "other")
        self.assertFailsWith("S4")

    def test_duplicate_yaml_key_is_input_error(self) -> None:
        self.write_reg(GOOD.replace("    version: 1\n", "    version: 1\n    version: 2\n", 1))
        code, errors, _ = self.run_check()
        self.assertEqual(code, 2)
        self.assertIn("重複したキー", errors[0])

    def test_alias_is_input_error(self) -> None:
        self.write_reg(GOOD.replace("title: demo", "title: &t demo\n  source_version: *t"))
        code, _, _ = self.run_check()
        self.assertEqual(code, 2)

    def test_schema_violation_missing_field(self) -> None:
        self.write_reg(GOOD.replace("    status: active\n", "", 1))
        self.assertFailsWith("S2")

    def test_schema_violation_bad_id(self) -> None:
        self.write_reg(GOOD.replace("id: LGT-001.1", "id: LGT-001.0", 1))
        self.assertFailsWith("S2")

    def test_schema_violation_unknown_method(self) -> None:
        self.write_reg(GOOD.replace("methods: [review]", "methods: [guess]", 1))
        self.assertFailsWith("S2")

    def test_deprecated_requires_reason(self) -> None:
        self.write_reg(GOOD.replace("status: active", "status: deprecated", 1))
        self.assertFailsWith("S2")

    def test_document_id_must_match_file(self) -> None:
        self.write_reg(GOOD.replace("id: demo", "id: other"))
        self.assertFailsWith("S3")

    def test_unknown_parent_fails(self) -> None:
        self.write_reg(GOOD.replace("parent: LGT-001", "parent: LGT-009", 1))
        self.assertFailsWith("S5")

    def test_unknown_parent_in_planning_fails(self) -> None:
        reg = GOOD + entry("XYZ-01.1", "本文C", "レビュー")
        self.write_reg(reg)
        self.write_spec(SPEC.replace("<!-- requirements:end -->", "| XYZ-01.1 | 本文C | レビュー |\n<!-- requirements:end -->"))
        self.assertFailsWith("S5")

    def test_statement_edit_without_fingerprint_fails(self) -> None:
        self.write_reg(GOOD.replace('statement: "本文A"', 'statement: "本文A改"'))
        self.write_spec(SPEC.replace("本文A", "本文A改"))
        self.assertFailsWith("S6")

    def test_table_text_mismatch_fails(self) -> None:
        self.write_spec(SPEC.replace("本文B", "本文B改"))
        self.assertFailsWith("S8")

    def test_table_verification_mismatch_fails(self) -> None:
        self.write_spec(SPEC.replace("| 本文B | レビュー |", "| 本文B | 差分テスト |"))
        self.assertFailsWith("S8")

    def test_unregistered_table_row_fails(self) -> None:
        self.write_spec(SPEC.replace("<!-- requirements:end -->", "| LGT-002.1 | 本文C | レビュー |\n<!-- requirements:end -->"))
        self.assertFailsWith("S8")

    def test_deprecated_entry_left_in_table_fails(self) -> None:
        dep = "    deprecated:\n      reason: test\n      issue: E23-01\n"
        reg = HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry(
            "LGT-001.2", "本文B", "レビュー", status="deprecated", extra=dep)
        self.write_reg(reg)
        self.assertFailsWith("S8")

    def test_superseded_by_must_exist(self) -> None:
        dep = "    deprecated:\n      reason: test\n      issue: E23-01\n      superseded_by: [LGT-001.9]\n"
        reg = HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry(
            "LGT-001.2", "本文B", "レビュー", status="deprecated", extra=dep)
        self.write_reg(reg)
        self.write_spec(SPEC.replace("| LGT-001.2 | 本文B | レビュー |\n", ""))
        self.assertFailsWith("S7")


class BaseComparisonTests(Fixture):
    def setUp(self) -> None:
        super().setUp()
        self.commit_base()

    def test_unchanged_passes(self) -> None:
        self.assertEqual(self.run_check("HEAD"), (0, [], []))

    def test_deleting_id_fails(self) -> None:
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト"))
        self.write_spec(SPEC.replace("| LGT-001.2 | 本文B | レビュー |\n", ""))
        self.assertFailsWith("B1", "HEAD")

    def test_statement_change_without_version_bump_fails(self) -> None:
        self.write_reg(GOOD.replace('"本文B"', '"本文B改"').replace(
            cr.statement_sha256("本文B"), cr.statement_sha256("本文B改")))
        self.write_spec(SPEC.replace("本文B", "本文B改"))
        self.assertFailsWith("B4", "HEAD")

    def test_version_bump_without_change_fails(self) -> None:
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト", version=2) + entry("LGT-001.2", "本文B", "レビュー"))
        self.assertFailsWith("B4", "HEAD")

    def test_statement_change_with_bump_passes_and_is_listed_for_review(self) -> None:
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry("LGT-001.2", "本文B改", "レビュー", version=2))
        self.write_spec(SPEC.replace("本文B", "本文B改"))
        code, errors, review = self.run_check("HEAD")
        self.assertEqual((code, errors), (0, []))
        self.assertEqual(len(review), 1)
        self.assertIn("LGT-001.2", review[0])
        self.assertIn("statement 変更（version 1 → 2）", review[0])

    def test_verification_change_is_listed_for_review(self) -> None:
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry("LGT-001.2", "本文B", "差分テスト"))
        self.write_spec(SPEC.replace("| 本文B | レビュー |", "| 本文B | 差分テスト |"))
        code, errors, review = self.run_check("HEAD")
        self.assertEqual((code, errors), (0, []))
        self.assertTrue(any("verification 変更" in r for r in review))

    def test_new_id_must_start_at_version_1(self) -> None:
        self.write_reg(GOOD + entry("LGT-002.1", "本文C", "レビュー", version=3))
        self.write_spec(SPEC.replace("<!-- requirements:end -->", "| LGT-002.1 | 本文C | レビュー |\n<!-- requirements:end -->"))
        self.assertFailsWith("B4", "HEAD")

    def _deprecate_b(self) -> None:
        dep = "    deprecated:\n      reason: test\n      issue: E23-01\n"
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry(
            "LGT-001.2", "本文B", "レビュー", status="deprecated", extra=dep))
        self.write_spec(SPEC.replace("| LGT-001.2 | 本文B | レビュー |\n", ""))

    def test_deprecation_passes_and_is_listed(self) -> None:
        self._deprecate_b()
        code, errors, review = self.run_check("HEAD")
        self.assertEqual((code, errors), (0, []))
        self.assertTrue(any("status active → deprecated" in r for r in review))

    def test_reusing_deprecated_id_fails(self) -> None:
        self._deprecate_b()
        self.commit_base()
        # Reuse the retired id for a different requirement.
        self.write_reg(HEADER + entry("LGT-001.1", "本文A", "境界値テスト") + entry("LGT-001.2", "別の本文", "レビュー", version=2))
        self.write_spec(SPEC.replace("本文B", "別の本文"))
        self.assertFailsWith("B2", "HEAD")
        self.assertFailsWith("B3", "HEAD")

    def test_unknown_base_is_input_error(self) -> None:
        code, _, _ = self.run_check("no-such-ref")
        self.assertEqual(code, 2)


class RepositoryTests(unittest.TestCase):
    def test_repository_registries_pass(self) -> None:
        out = io.StringIO()
        with redirect_stdout(out), redirect_stderr(io.StringIO()):
            code = cr.main(["--root", str(REPO_ROOT)])
        self.assertEqual(code, 0, out.getvalue())

    def test_lighting_registry_covers_every_spec_requirement(self) -> None:
        text = (REPO_ROOT / "docs/requirements/lighting.md").read_text(encoding="utf-8")
        table_ids = {row[0] for row in cr.parse_marked_table(text, "requirements")}
        reg = cr.load_registry_files(REPO_ROOT, ["requirements/lighting.yaml"])[0]
        active = {r["id"] for r in reg.data["requirements"] if r["status"] == "active"}
        self.assertEqual(table_ids, active)
        self.assertEqual(len(active), 22)


if __name__ == "__main__":
    unittest.main()
