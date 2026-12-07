#!/usr/bin/env python3
"""Self-test of check_impact.py (Issue E12-03): stored outputs pass, broken copies fail.

Run: python3 -m unittest discover -s tools/impact/scripts -p 'test_*.py' -v
"""
import copy
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import check_impact as ci  # noqa: E402

ROOT = ci.ROOT
EXP = ROOT / "testdata" / "impact" / "engine-cases" / "expected"
GRAPHS = ROOT / "testdata" / "impact" / "diff-cases" / "c04-function-body-changed"


def load(name):
    return json.loads((EXP / name).read_text(encoding="utf-8"))


class CheckImpactTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        schema = json.loads(ci.SCHEMA.read_text(encoding="utf-8"))
        cls.validator = ci.jsonschema.Draft202012Validator(schema)
        cls.base_raw = (GRAPHS / "base.json").read_bytes()
        cls.head_raw = (GRAPHS / "head.json").read_bytes()

    def errors(self, doc, graphs=True):
        raw = ci.canonical(doc)
        if graphs:
            return ci.check_doc(raw, self.validator, json.loads(self.base_raw), json.loads(self.head_raw), self.base_raw, self.head_raw)
        return ci.check_doc(raw, self.validator)

    def test_stored_outputs_pass(self):
        self.assertEqual(self.errors(load("c04-function-body-changed.json")), [])
        self.assertEqual(self.errors(load("c19-invalid-head-graph.json"), graphs=False), [])

    def mutated(self, f):
        doc = copy.deepcopy(load("c04-function-body-changed.json"))
        f(doc)
        return self.errors(doc)

    def test_negative_cases(self):
        def node(doc, nid):
            return next(n for n in doc["impact"]["nodes"] if n["id"] == nid)

        cases = {
            "missing base commit": lambda d: d["base"].pop("commit"),
            "bad commit": lambda d: d["head"].__setitem__("commit", "HEAD"),
            "missing extractor versions": lambda d: d["head"].__setitem__("extractors", None),
            "unknown field": lambda d: d["impact"].__setitem__("extra", 1),
            "path removed": lambda d: node(d, "req:MIN-001")["path"]["hops"].pop(),
            "path not connected": lambda d: node(d, "req:MIN-001")["path"]["hops"].pop(1),
            "hop edge not in graph": lambda d: node(d, "tr:mini/T-001")["path"]["hops"][0].__setitem__(
                "edge", "fn:kd_mini_domain::decide -declares_transition-> tr:mini/T-999"),
            "wrong depth": lambda d: node(d, "req:MIN-001").__setitem__("depth", 1),
            "summary not counting unknown": lambda d: d["impact"]["summary"].__setitem__("total", 5),
            "direct with long path": lambda d: node(d, "req:MIN-001").__setitem__("classification", "direct"),
            "missing F4": lambda d: (node(d, "req:MIN-001").__setitem__("classification", "unknown"),
                                     d["impact"]["summary"].__setitem__("unknown", 1),
                                     d["impact"]["summary"].__setitem__("transitive", 1)),
            "wrong graph hash": lambda d: d["base"].__setitem__("graph_sha256", "0" * 64),
            "input error without F1": lambda d: (d.__setitem__("status", "input_error"),),
        }
        for name, f in cases.items():
            with self.subTest(name):
                self.assertNotEqual(self.mutated(f), [], name)

    def test_non_canonical_bytes_fail(self):
        doc = load("c04-function-body-changed.json")
        raw = json.dumps(doc, ensure_ascii=False).encode("utf-8")
        self.assertIn("not in canonical serialization", ci.check_doc(raw, self.validator))


if __name__ == "__main__":
    unittest.main()
