"""Self-tests for check_graph.py (Issue E11-01).

Positive cases: the lighting sample graph and the synthetic all-kinds fixture.
Negative cases: testdata/graph/schema-cases/invalid-*.json, each with the expected error code
listed in expected-results.json.
"""

from __future__ import annotations

import copy
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import check_graph as cg  # noqa: E402

CASES_DIR = cg.REPO_ROOT / "testdata" / "graph" / "schema-cases"
EVIDENCE_SCHEMA = cg.REPO_ROOT / "docs" / "schemas" / "evidence-v0.schema.json"
EVIDENCE_VALID = cg.REPO_ROOT / "scripts" / "evidence" / "tests" / "fixtures" / "valid" / "v01-tool-test-run-passed.json"


def codes(errs: list[tuple[str, str]]) -> set[str]:
    return {code for code, _ in errs}


class SchemaFileTest(unittest.TestCase):
    def test_schema_is_valid_draft_2020_12(self) -> None:
        import jsonschema

        jsonschema.Draft202012Validator.check_schema(cg.load_schema())

    def test_schema_file_parses_strictly(self) -> None:
        # The schema itself is UTF-8 JSON without duplicate keys or floats.
        cg.load_document(cg.SCHEMA_PATH.read_bytes())


class SampleTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = cg.load_schema()
        cls.raw = cg.DEFAULT_SAMPLE.read_bytes()
        cls.doc = json.loads(cls.raw)
        cls.src = cg.lighting_sources()

    def test_sample_is_valid(self) -> None:
        self.assertEqual(cg.check_document(self.raw, self.schema), [])

    def test_sample_covers_lighting_spec(self) -> None:
        self.assertEqual(cg.coverage_errors(self.doc, self.src), [])

    def test_sample_counts_match_sources(self) -> None:
        kinds = [n["kind"] for n in self.doc["nodes"]]
        self.assertEqual(kinds.count("Transition"), len(self.src["rows"]))
        branch = [n for n in self.doc["nodes"] if n["kind"] == "Requirement" and "." in n["id"]]
        self.assertEqual(len(branch), len(self.src["reqs"]))
        self.assertEqual(kinds.count("Test"), len(self.src["golden"]))

    def test_coverage_detects_missing_transition(self) -> None:
        doc = copy.deepcopy(self.doc)
        doc["nodes"] = [n for n in doc["nodes"] if n["id"] != "tr:lighting/T-069"]
        doc["edges"] = [e for e in doc["edges"] if "tr:lighting/T-069" not in (e["from"], e["to"])]
        msgs = [m for _, m in cg.coverage_errors(doc, self.src)]
        self.assertTrue(any("T-069" in m for m in msgs), msgs)

    def test_coverage_detects_missing_requirement(self) -> None:
        doc = copy.deepcopy(self.doc)
        doc["nodes"] = [n for n in doc["nodes"] if n["id"] != "req:LGT-005.6"]
        msgs = [m for _, m in cg.coverage_errors(doc, self.src)]
        self.assertTrue(any("LGT-005.6" in m for m in msgs), msgs)

    def test_coverage_detects_changed_transition_fingerprint(self) -> None:
        doc = copy.deepcopy(self.doc)
        node = next(n for n in doc["nodes"] if n["id"] == "tr:lighting/T-001")
        node["fingerprint"] = "sha256:" + "0" * 64
        msgs = [m for _, m in cg.coverage_errors(doc, self.src)]
        self.assertTrue(any("tr:lighting/T-001: fingerprint" in m for m in msgs), msgs)

    def test_sample_ids_have_no_paths_or_line_numbers(self) -> None:
        for n in self.doc["nodes"]:
            self.assertNotIn(".rs", n["id"])
            self.assertNotIn("/Users/", n["id"])
            self.assertFalse(n["id"].split(":", 1)[1].startswith("/"), n["id"])

    def test_digest_is_deterministic(self) -> None:
        again = cg.canonical_bytes(json.loads(self.raw))
        self.assertEqual(again, self.raw)
        self.assertEqual(cg.graph_digest(again), cg.graph_digest(self.raw))

    def test_digest_matches_evidence_v0_graph_sha256(self) -> None:
        # graph.md section 8: the content hash is referenced from evidence-v0 links[].graph_sha256,
        # whose pattern is bare hex (docs/schemas/evidence-v0.schema.json $defs/sha256).
        import jsonschema

        evidence_schema = json.loads(EVIDENCE_SCHEMA.read_text(encoding="utf-8"))
        record = json.loads(EVIDENCE_VALID.read_text(encoding="utf-8"))
        validator = jsonschema.Draft202012Validator(evidence_schema)
        digest = cg.graph_digest(self.raw)
        record["links"] = [{"id": "test:golden/lighting/S06", "graph_sha256": digest}]
        self.assertEqual([e.message for e in validator.iter_errors(record)], [])
        record["links"][0]["graph_sha256"] = "sha256:" + digest
        self.assertNotEqual(list(validator.iter_errors(record)), [])

    def test_requirement_fingerprint_equals_registry_statement_sha256(self) -> None:
        for rid, entry in self.src["reqs"].items():
            node = next(n for n in self.doc["nodes"] if n["id"] == f"req:{rid}")
            self.assertEqual(node["fingerprint"], "sha256:" + entry["statement_sha256"])

    def test_coverage_detects_changed_requirement_statement(self) -> None:
        src = copy.deepcopy(self.src)
        entry = src["reqs"]["LGT-003.2"]
        entry["statement"] += "（変更）"
        msgs = [m for _, m in cg.coverage_errors(self.doc, src)]
        self.assertTrue(any("req:LGT-003.2: attributes.text" in m for m in msgs), msgs)
        self.assertTrue(any("req:LGT-003.2: fingerprint" in m for m in msgs), msgs)


class SchemaCaseTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.schema = cg.load_schema()
        cls.expected = json.loads((CASES_DIR / "expected-results.json").read_text(encoding="utf-8"))

    def test_every_case_file_is_listed(self) -> None:
        listed = set(self.expected["valid"]) | set(self.expected["invalid"])
        present = {p.name for p in CASES_DIR.glob("*.json")} - {"expected-results.json"}
        self.assertEqual(listed, present)

    def test_valid_cases_pass(self) -> None:
        for name in self.expected["valid"]:
            with self.subTest(case=name):
                errs = cg.check_document((CASES_DIR / name).read_bytes(), self.schema)
                self.assertEqual(errs, [])

    def test_invalid_cases_are_rejected_with_expected_code(self) -> None:
        for name, code in sorted(self.expected["invalid"].items()):
            with self.subTest(case=name):
                errs = cg.check_document((CASES_DIR / name).read_bytes(), self.schema)
                self.assertIn(code, codes(errs), errs)

    def test_required_negative_categories_exist(self) -> None:
        # Verification plan of E11-01: duplicate ID, invalid edge, dangling reference.
        got = set(self.expected["invalid"].values())
        for code in ("E-DUP-NODE", "E-INVALID-EDGE", "E-DANGLING"):
            self.assertIn(code, got)

    def test_valid_fixture_covers_every_kind(self) -> None:
        schema = cg.load_schema()
        doc = json.loads((CASES_DIR / "valid-all-kinds.json").read_text(encoding="utf-8"))
        self.assertEqual({n["kind"] for n in doc["nodes"]}, set(schema["$defs"]["nodeKind"]["enum"]))
        self.assertEqual({e["kind"] for e in doc["edges"]}, set(schema["$defs"]["edgeKind"]["enum"]))
        self.assertEqual({e["origin"] for e in doc["edges"]}, {"declared", "extracted", "inferred"})

    def test_recursion_cycles_are_accepted_and_traversal_terminates(self) -> None:
        doc = json.loads((CASES_DIR / "valid-all-kinds.json").read_text(encoding="utf-8"))
        adj: dict[str, list[str]] = {}
        for e in doc["edges"]:
            if e["kind"] == "depends_on":
                adj.setdefault(e["from"], []).append(e["to"])
        cycle = cg._find_cycle(adj)  # visited-set traversal; must return instead of looping
        self.assertIsNotNone(cycle)
        self.assertEqual(cycle[0], cycle[-1])


if __name__ == "__main__":
    unittest.main()
