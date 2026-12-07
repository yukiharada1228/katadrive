#!/usr/bin/env python3
"""check_evidence と evidence-v0 スキーマの自己テスト（Issue E23-03）．

  python3 -m unittest discover -s scripts/evidence/tests -v

正例（fixtures/valid/*.json，docs/architecture/evidence.md の例）が合格し，
負例（cases.json の negative，fixtures/invalid/*.json）が期待した箇所で拒否されることを確かめる．
"""
import copy
import io
import json
import os
import re
import sys
import tempfile
import unittest
from contextlib import redirect_stderr, redirect_stdout
from pathlib import Path

HERE = Path(__file__).resolve().parent
PKG = HERE.parent
REPO = PKG.parent.parent
sys.path.insert(0, str(PKG))

import check_evidence  # noqa: E402

SCHEMA_PATH = REPO / "docs" / "schemas" / "evidence-v0.schema.json"
DOC_PATH = REPO / "docs" / "architecture" / "evidence.md"
VALID = sorted((HERE / "fixtures" / "valid").glob("*.json"))
INVALID = sorted((HERE / "fixtures" / "invalid").glob("*.json"))
CASES = json.loads((HERE / "cases.json").read_text(encoding="utf-8"))


def run(argv):
    out, err = io.StringIO(), io.StringIO()
    with redirect_stdout(out), redirect_stderr(err):
        code = check_evidence.main(argv)
    return code, out.getvalue(), err.getvalue()


def unescape(token):
    return token.replace("~1", "/").replace("~0", "~")


def apply_ops(doc, ops):
    doc = copy.deepcopy(doc)
    for op in ops:
        ptr = op.get("set", op.get("del"))
        parts = [unescape(p) for p in ptr.split("/")[1:]]
        node = doc
        for p in parts[:-1]:
            node = node[int(p)] if isinstance(node, list) else node[p]
        last = parts[-1]
        if isinstance(node, list):
            last = int(last)
        if "set" in op:
            node[last] = op["value"]
        else:
            del node[last]
    return doc


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.schema = json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))
        cls.validator = check_evidence.make_validator(cls.schema)
        cls.abs_re = re.compile(cls.schema["$defs"]["noAbsolutePath"]["not"]["pattern"])

    def errors(self, record):
        return check_evidence.check_record(record, self.validator, self.abs_re, [])

    def load(self, name):
        return json.loads((HERE / "fixtures" / "valid" / name).read_text(encoding="utf-8"))


class SchemaShape(Base):
    def test_schema_is_valid_draft_2020_12(self):
        import jsonschema
        jsonschema.Draft202012Validator.check_schema(self.schema)
        self.assertEqual(self.schema["$schema"], "https://json-schema.org/draft/2020-12/schema")

    def test_result_domain_distinguishes_not_run_and_timeout(self):
        domain = self.schema["$defs"]["result"]["enum"]
        self.assertEqual(domain, ["passed", "failed", "not_run", "error", "timeout"])

    def test_required_fields_cover_scope(self):
        required = set(self.schema["required"])
        for key in ["source", "config", "tools", "inputs", "commands", "result", "started_at", "finished_at",
                    "schema", "schema_version"]:
            self.assertIn(key, required)
        self.assertEqual(set(self.schema["properties"]["source"]["required"]),
                         {"commit", "base_commit", "head_commit", "worktree_clean", "worktree_patch"})

    def test_no_free_form_objects(self):
        # Every object in the schema must forbid unknown keys, so that no field escapes the path rules.
        def walk(node, path):
            if isinstance(node, dict):
                if node.get("type") == "object":
                    self.assertIs(node.get("additionalProperties"), False, path)
                for k, v in node.items():
                    walk(v, path + "/" + k)
            elif isinstance(node, list):
                for i, v in enumerate(node):
                    walk(v, f"{path}/{i}")
        walk(self.schema, "")


class Positive(Base):
    def test_valid_fixtures_pass(self):
        self.assertGreaterEqual(len(VALID), 4)
        for path in VALID:
            with self.subTest(path.name):
                self.assertEqual(self.errors(json.loads(path.read_text(encoding="utf-8"))), [])

    def test_positive_variants_pass(self):
        for case in CASES["positive_variants"]:
            with self.subTest(case["name"]):
                record = apply_ops(self.load(case["base"]), case["ops"])
                self.assertEqual(self.errors(record), [])

    def test_example_in_architecture_doc_passes(self):
        text = DOC_PATH.read_text(encoding="utf-8")
        blocks = [b for b in re.findall(r"```json\n(.*?)```", text, re.S) if '"katadrive.evidence"' in b]
        self.assertGreaterEqual(len(blocks), 1)
        for i, block in enumerate(blocks):
            with self.subTest(i):
                self.assertEqual(self.errors(json.loads(block)), [])

    def test_cli_exit_zero(self):
        code, out, _ = run([str(p) for p in VALID])
        self.assertEqual(code, 0, out)


class Negative(Base):
    def test_cases_rejected_at_expected_place(self):
        self.assertGreaterEqual(len(CASES["negative"]), 30)
        for case in CASES["negative"]:
            with self.subTest(case["name"]):
                record = apply_ops(self.load(case["base"]), case["ops"])
                errs = self.errors(record)
                self.assertTrue(errs, "expected rejection")
                self.assertTrue(any(all(x in e for x in case["expect"]) for e in errs),
                                f"no error contains {case['expect']}: {errs}")

    def test_invalid_fixture_files_rejected_by_cli(self):
        self.assertGreaterEqual(len(INVALID), 1)
        for path in INVALID:
            with self.subTest(path.name):
                code, out, _ = run([str(path)])
                self.assertEqual(code, 1, out)
                self.assertIn("/commands/0/cmd", out)

    def test_every_acceptance_criterion_has_negative_cases(self):
        acs = {c["ac"] for c in CASES["negative"]}
        for ac in (1, 2, 3):
            self.assertIn(ac, acs)

    def test_local_identity_rule(self):
        record = self.load("v01-tool-test-run-passed.json")
        record["notes"] = "built on host buildhost-42 by user zed"
        errs = check_evidence.check_record(record, self.validator, self.abs_re, ["buildhost-42"])
        self.assertTrue(any("(S-7)" in e for e in errs), errs)
        self.assertEqual(check_evidence.check_record(record, self.validator, self.abs_re, ["otherhost"]), [])


class CliInputErrors(Base):
    def test_unreadable_json_exits_2(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "broken.json"
            p.write_text("{not json", encoding="utf-8")
            code, _, err = run([str(p)])
            self.assertEqual(code, 2, err)

    def test_missing_schema_exits_2(self):
        with tempfile.TemporaryDirectory() as d:
            code, _, _ = run(["--schema", os.path.join(d, "none.json"), str(VALID[0])])
            self.assertEqual(code, 2)


if __name__ == "__main__":
    unittest.main()
