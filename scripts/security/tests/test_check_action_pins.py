"""Unit tests for check_action_pins.py (Issue E26-02): negative and positive cases."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

import check_action_pins as cap  # noqa: E402

SHA = "11bd71901bbe5b1630ceea73d27597364c9af683"


def problems(text: str) -> list[str]:
    _, ps = cap.check_text(text, "wf.yml")
    return [p.message for p in ps]


class PositiveCases(unittest.TestCase):
    def test_sha_with_trailing_version_comment(self):
        self.assertEqual(problems(f"      - uses: actions/checkout@{SHA} # v4.2.2\n"), [])

    def test_sha_with_version_comment_above(self):
        text = f"      # actions/checkout v4.2.2\n      - uses: actions/checkout@{SHA}\n"
        self.assertEqual(problems(text), [])

    def test_version_comment_above_named_step(self):
        text = (f"      # actions/upload-artifact v7.0.2\n      - name: Save\n"
                f"        if: always()\n        uses: actions/upload-artifact@{SHA}\n")
        self.assertEqual(problems(text), [])

    def test_quoted_ref(self):
        self.assertEqual(problems(f"    - uses: 'actions/checkout@{SHA}' # v4.2.2\n"), [])

    def test_subpath_action(self):
        self.assertEqual(problems(f"  - uses: github/codeql-action/init@{SHA} # v3.0.0\n"), [])

    def test_local_reusable_workflow(self):
        self.assertEqual(problems("    uses: ./.github/workflows/ci.yml\n"), [])

    def test_docker_digest(self):
        text = "  - uses: docker://alpine@sha256:" + "a" * 64 + "\n"
        self.assertEqual(problems(text), [])

    def test_counts_references(self):
        n, _ = cap.check_text(f"- uses: ./x\n- uses: a/b@{SHA} # v1\nname: uses: no\n", "wf.yml")
        self.assertEqual(n, 2)

    def test_repository_workflows_pass(self):
        files = cap.default_files()
        self.assertTrue(files)
        for f in files:
            _, ps = cap.check_text(f.read_text(encoding="utf-8"), str(f))
            self.assertEqual(ps, [], f"{f}: {ps}")


class NegativeCases(unittest.TestCase):
    def test_tag_fails(self):
        self.assertEqual(len(problems("      - uses: actions/checkout@v4\n")), 1)

    def test_branch_fails(self):
        self.assertEqual(len(problems("      - uses: actions/checkout@main\n")), 1)

    def test_short_sha_fails(self):
        self.assertEqual(len(problems("      - uses: actions/checkout@11bd719 # v4.2.2\n")), 1)

    def test_uppercase_sha_fails(self):
        self.assertEqual(len(problems(f"      - uses: actions/checkout@{SHA.upper()} # v4.2.2\n")), 1)

    def test_missing_ref_fails(self):
        self.assertEqual(len(problems("      - uses: actions/checkout\n")), 1)

    def test_docker_tag_fails(self):
        self.assertEqual(len(problems("      - uses: docker://alpine:3.20\n")), 1)

    def test_missing_version_comment_fails(self):
        msgs = problems(f"      - uses: actions/checkout@{SHA}\n")
        self.assertEqual(len(msgs), 1)
        self.assertIn("version", msgs[0])

    def test_unrelated_comment_above_fails(self):
        text = f"      # Checkout v2 of the docs\n      - uses: other/action@{SHA}\n"
        self.assertEqual(len(problems(text)), 1)

    def test_comment_of_previous_step_is_not_used(self):
        text = (f"      # actions/checkout v4.2.2\n      - uses: actions/checkout@{SHA}\n"
                f"      - name: Next\n        uses: actions/other@{SHA}\n")
        self.assertEqual(len(problems(text)), 1)

    def test_main_exit_code(self):
        with tempfile.TemporaryDirectory() as d:
            bad = Path(d) / "bad.yml"
            bad.write_text("jobs:\n  a:\n    steps:\n      - uses: actions/checkout@v4\n")
            good = Path(d) / "good.yml"
            good.write_text(f"jobs:\n  a:\n    steps:\n      - uses: actions/checkout@{SHA} # v4.2.2\n")
            self.assertEqual(cap.main([str(bad)]), 1)
            self.assertEqual(cap.main([str(good)]), 0)


if __name__ == "__main__":
    unittest.main()
