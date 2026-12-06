#!/usr/bin/env python3
"""check_claims の自己テスト（標準ライブラリの unittest のみ）．

  python3 -m unittest discover -s scripts/check_claims/tests -v
"""
import io
import json
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.dirname(HERE)
REPO = os.path.abspath(os.path.join(PKG, os.pardir, os.pardir))
sys.path.insert(0, PKG)

import check_claims  # noqa: E402

CASES = json.load(open(os.path.join(HERE, "cases.json"), encoding="utf-8"))
GUIDELINE = os.path.join(REPO, "docs", "claims-guideline.md")


def run(argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = check_claims.main(argv)
    return code, out.getvalue(), err.getvalue()


class RuleCases(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.cfg = check_claims.load_config(check_claims.DEFAULT_RULES)

    def violations(self, text):
        findings, errors = check_claims.check_text(text, "<case>", self.cfg)
        self.assertEqual(errors, [], text)
        return sorted({f.rule.id for f in findings if not f.exempt})

    def test_negative_cases_are_detected(self):
        for case in CASES["negative"]:
            with self.subTest(text=case["text"]):
                got = self.violations(case["text"])
                for rid in case["expect"]:
                    self.assertIn(rid, got)

    def test_positive_cases_pass(self):
        for case in CASES["positive"]:
            with self.subTest(text=case["text"]):
                self.assertEqual(self.violations(case["text"]), [])

    def test_every_rule_has_a_negative_case(self):
        covered = {rid for c in CASES["negative"] for rid in c["expect"]}
        for rule in self.cfg.rules:
            self.assertIn(rule.id, covered, f"{rule.id} に負例がない")

    def test_five_categories_have_rules(self):
        cats = {r.category for r in self.cfg.rules}
        self.assertEqual(cats, {"autosar", "asil", "wcet", "production", "effort"})

    def test_marker_errors_are_reported(self):
        for case in CASES["marker_errors"]:
            with self.subTest(note=case["note"]):
                _, errors = check_claims.check_text(case["text"], "<case>", self.cfg)
                self.assertTrue(errors, case["note"])

    def test_line_marker_only_exempts_named_rule(self):
        text = "<!-- claims-allow: CLM-AUT-01 理由: テスト -->\nAUTOSAR準拠で，ISO 26262に準拠している．"
        self.assertEqual(self.violations(text), ["CLM-ASIL-02"])

    def test_block_marker_exempts_until_end(self):
        text = ("<!-- claims-allow-begin: 一覧表 -->\n| AUTOSAR準拠 |\n<!-- claims-allow-end -->\n"
                "AUTOSAR準拠である．")
        findings, errors = check_claims.check_text(text, "<case>", self.cfg)
        self.assertEqual(errors, [])
        self.assertEqual([f.line for f in findings if f.exempt], [2])
        self.assertEqual([f.line for f in findings if not f.exempt], [4])


    def test_non_goals_section_is_negation_context(self):
        text = ("## Non-goals\n- AUTOSAR準拠の主張\n\n## Deliverables\n- AUTOSAR準拠のC shim\n"
                "## 非目標\n### 詳細\n- WCET保証\n# 次の章\n- WCET保証\n")
        findings, errors = check_claims.check_text(text, "<case>", self.cfg)
        self.assertEqual(errors, [])
        self.assertEqual([f.line for f in findings if f.exempt], [2, 8])
        self.assertEqual([f.line for f in findings if not f.exempt], [5, 10])

    def test_heading_inside_code_fence_is_ignored(self):
        text = "```sh\n# Non-goals\n```\nAUTOSAR準拠である．\n"
        self.assertEqual(self.violations(text), ["CLM-AUT-01"])

    def test_marker_inside_inline_code_is_not_a_marker(self):
        text = "書式は `<!-- claims-allow: 規則ID 理由: … -->` とする．AUTOSAR準拠である．"
        findings, errors = check_claims.check_text(text, "<case>", self.cfg)
        self.assertEqual(errors, [])
        self.assertEqual([f.rule.id for f in findings if not f.exempt], ["CLM-AUT-01"])

    def test_exception_file_entry(self):
        cfg = check_claims.load_config(check_claims.DEFAULT_RULES, check_claims.DEFAULT_EXCEPTIONS)
        line = "- Ferrocene: https://github.com/ferrocene/ferrocene — 適格性評価済みRustツールチェーンの情報．"
        fs, _ = check_claims.check_text(line, "docs/katadrive_agent_spec_v0.2.md", cfg)
        self.assertTrue(fs and all(f.exempt for f in fs))
        fs, _ = check_claims.check_text(line, "docs/other.md", cfg)
        self.assertTrue(any(not f.exempt for f in fs))


class CommandLine(unittest.TestCase):
    def test_negative_fixture_file_fails(self):
        code, out, _ = run([os.path.join(HERE, "fixtures", "negative-release-notes.md"), "--root", REPO])
        self.assertEqual(code, 1)
        for cat in ("CLM-AUT", "CLM-ASIL", "CLM-WCET", "CLM-PRD", "CLM-EFF"):
            self.assertIn(cat, out)

    def test_positive_fixture_file_passes(self):
        code, out, _ = run([os.path.join(HERE, "fixtures", "positive-release-notes.md"), "--root", REPO])
        self.assertEqual(code, 0, out)

    def test_stdin_issue_body(self):
        old = sys.stdin
        sys.stdin = io.StringIO("## Summary\nKataDriveはASIL D対応です．\n")
        try:
            code, out, _ = run(["-", "--label", "issue#1"])
        finally:
            sys.stdin = old
        self.assertEqual(code, 1)
        self.assertIn("issue#1:2:", out)

    def test_marker_error_exit_code(self):
        with tempfile.NamedTemporaryFile("w", suffix=".md", delete=False, encoding="utf-8") as f:
            f.write("<!-- claims-allow-begin: 未終了 -->\n本文\n")
        try:
            code, _, _ = run([f.name])
        finally:
            os.unlink(f.name)
        self.assertEqual(code, 2)

    def test_repository_documents_pass(self):
        code, out, err = run(["--root", REPO])
        self.assertEqual(code, 0, out + err)

    def test_default_targets_include_readme_docs_and_release_notes(self):
        self.assertTrue(check_claims.match_glob("README.md", "README*"))
        self.assertTrue(check_claims.match_glob("docs/claims-guideline.md", "docs/**/*.md"))
        self.assertTrue(check_claims.match_glob("docs/research/a.md", "docs/**/*.md"))
        self.assertTrue(check_claims.match_glob("release-notes/v0.1.md", "release-notes/**/*.md"))
        self.assertTrue(check_claims.match_glob("CHANGELOG.md", "CHANGELOG*"))
        self.assertTrue(check_claims.match_glob("scripts/check_claims/tests/fixtures/x.md",
                                                "scripts/check_claims/tests/**"))


class Guideline(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        with open(GUIDELINE, encoding="utf-8") as f:
            cls.text = f.read()
        cls.cfg = check_claims.load_config(check_claims.DEFAULT_RULES)

    def test_guideline_lists_every_rule_id(self):
        for rule in self.cfg.rules:
            self.assertIn(rule.id, self.text, f"ガイドラインに {rule.id} がない")

    def test_guideline_covers_five_areas(self):
        for heading in ("AUTOSAR", "ASIL", "WCET", "量産利用", "工数削減率"):
            self.assertRegex(self.text, re.compile(r"^###? .*" + heading, re.M), heading)


if __name__ == "__main__":
    unittest.main()
