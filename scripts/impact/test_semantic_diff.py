"""Self-tests for the semantic diff reference rules and fixtures (Issue E12-01, IMP-01).

Run: python3 -m unittest discover -s scripts/impact -p 'test_*.py' -v
"""

import copy
import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import make_diff_cases  # noqa: E402
import semantic_diff as sd  # noqa: E402

CASES = sd.CASES_DIR
INVALID_GRAPHS = {("c19-invalid-head-graph", "head")}


def run_case(name: str) -> tuple[int, dict]:
    return sd.run(CASES / name / "base.json", CASES / name / "head.json")


def node_entries(doc: dict, cls: str) -> list[dict]:
    return [n for n in doc["nodes"] if n["class"] == cls]


class FixtureIntegrity(unittest.TestCase):
    def test_all_cases_match_expected(self):
        self.assertEqual(sd.check_cases(CASES), 0)

    def test_fixture_graphs_are_valid_graph_v0_except_declared_negatives(self):
        schema = sd.check_graph.load_schema()
        for case in sorted(p for p in CASES.iterdir() if p.is_dir()):
            for side in ("base", "head"):
                errors = sd.check_graph.check_document((case / f"{side}.json").read_bytes(), schema)
                with self.subTest(case=case.name, side=side):
                    if (case.name, side) in INVALID_GRAPHS:
                        self.assertTrue(errors)
                    else:
                        self.assertEqual(errors, [])

    def test_committed_fixtures_equal_generator_output(self):
        with tempfile.TemporaryDirectory() as tmp:
            out = Path(tmp) / "diff-cases"
            make_diff_cases.main(["--out", str(out)])
            committed = sorted(p.relative_to(CASES).as_posix() for p in CASES.rglob("*.json"))
            generated = sorted(p.relative_to(out).as_posix() for p in out.rglob("*.json"))
            self.assertEqual(committed, generated)
            for rel in committed:
                with self.subTest(file=rel):
                    self.assertEqual((CASES / rel).read_bytes(), (out / rel).read_bytes())

    def test_tampered_expectation_is_detected(self):
        """Negative: a case whose expectation calls an undeclared rename `renamed` must not match."""
        _, got = run_case("c08-rename-without-migration")
        tampered = copy.deepcopy(got)
        tampered["nodes"] = [{
            "base_id": "fn:kd_mini_domain::decide", "class": "renamed", "edge_source": "both", "facets": [],
            "head_id": "fn:kd_mini_domain::step", "kind": "Function", "seeds": ["function_signature"],
        }]
        self.assertNotEqual(got, tampered)
        with tempfile.TemporaryDirectory() as tmp:
            case = Path(tmp) / "c08"
            case.mkdir()
            for f in ("base.json", "head.json"):
                (case / f).write_bytes((CASES / "c08-rename-without-migration" / f).read_bytes())
            (case / "expected.json").write_text(sd.dumps(tampered), encoding="utf-8")
            self.assertEqual(sd.check_cases(Path(tmp)), 1)


class AcceptanceRules(unittest.TestCase):
    def test_rename_without_migration_is_removed_plus_added(self):
        for name, old, new in (
            ("c08-rename-without-migration", "fn:kd_mini_domain::decide", "fn:kd_mini_domain::step"),
            ("c11-move-path-changed-without-migration", "fn:kd_mini_domain::decide", "fn:kd_mini_domain::logic::decide"),
        ):
            code, doc = run_case(name)
            with self.subTest(case=name):
                self.assertEqual(code, 0)
                self.assertEqual(node_entries(doc, "renamed"), [])
                self.assertEqual([n["base_id"] for n in node_entries(doc, "removed")], [old])
                self.assertEqual([n["head_id"] for n in node_entries(doc, "added")], [new])

    def test_rename_with_supersedes_is_renamed(self):
        for name, change in (("c09-rename-with-supersedes", "name"), ("c12-move-with-supersedes", "path")):
            _, doc = run_case(name)
            with self.subTest(case=name):
                renamed = node_entries(doc, "renamed")
                self.assertEqual(len(renamed), 1)
                self.assertEqual(renamed[0]["rename"]["id_change"], change)
                self.assertEqual(doc["edges"], [])  # edges are compared after mapping old ID -> new ID

    def test_removed_nodes_use_base_edges_and_added_nodes_use_head_edges(self):
        _, doc = run_case("c03-node-removed")
        removed = node_entries(doc, "removed")[0]
        self.assertEqual(removed["edge_source"], "base")
        for e in doc["edges"]:
            if removed["base_id"] in (e["base"] or {}).values():
                self.assertEqual(e["class"], "removed")
                self.assertIsNone(e["head"])
        _, doc = run_case("c02-node-added")
        added = node_entries(doc, "added")[0]
        self.assertEqual(added["edge_source"], "head")
        for e in doc["edges"]:
            if added["head_id"] in (e["head"] or {}).values():
                self.assertEqual(e["class"], "added")
                self.assertIsNone(e["base"])

    def test_null_fingerprint_is_never_unchanged(self):
        _, doc = run_case("c13-fingerprint-unavailable")
        self.assertEqual([(n["class"], n["head_id"]) for n in doc["nodes"]],
                         [("unknown", "port:mini/actuator-contract")])

    def test_location_only_change_is_unchanged_and_relocated(self):
        _, doc = run_case("c10-move-file-same-module-path")
        self.assertEqual([(n["class"], n["facets"]) for n in doc["nodes"]], [("unchanged", ["relocated"])])

    def test_configuration_changes(self):
        for name, seed in (("c15-configuration-changed", "config"), ("c16-toolchain-changed", "toolchain")):
            _, doc = run_case(name)
            with self.subTest(case=name):
                self.assertEqual(doc["comparability"], "configuration_changed")
                self.assertEqual(doc["nodes"][0]["seeds"], [seed])

    def test_input_errors_never_produce_a_diff(self):
        for name, code in (
            ("c17-configuration-id-mismatch", "D-CONFIG-MISMATCH"),
            ("c18-extractor-version-mismatch", "D-EXTRACTOR-MISMATCH"),
            ("c19-invalid-head-graph", "D-INVALID-GRAPH"),
        ):
            exit_code, doc = run_case(name)
            with self.subTest(case=name):
                self.assertEqual(exit_code, 2)
                self.assertEqual(doc["error"]["code"], code)
                self.assertNotIn("nodes", doc)
                self.assertNotIn("summary", doc)

    def test_schema_minor_mismatch_is_an_input_error(self):
        # graph-v0.schema.json accepts only 0.1.z, so this precondition is tested on parsed documents.
        base = json.loads((CASES / "c01-identical" / "base.json").read_text(encoding="utf-8"))
        head = copy.deepcopy(base)
        head["schema_version"] = "0.2.0"
        with self.assertRaises(sd.DiffInputError) as ctx:
            sd.check_preconditions(base, head)
        self.assertEqual(ctx.exception.code, "D-SCHEMA-MISMATCH")

    def test_output_is_deterministic(self):
        for name in ("c90-t1-welcome-lighting", "c23-supersedes-merge"):
            with self.subTest(case=name):
                self.assertEqual(sd.dumps(run_case(name)[1]), sd.dumps(run_case(name)[1]))

    def test_id_change_split(self):
        self.assertEqual(sd.id_change("fn:a::b::f", "fn:a::b::g"), "name")
        self.assertEqual(sd.id_change("fn:a::f", "fn:a::m::f"), "path")
        self.assertEqual(sd.id_change("tr:lighting/T-001", "tr:other/T-002"), "name_and_path")
        self.assertEqual(sd.id_change("port:lighting/a", "port:lighting/b"), "name")


if __name__ == "__main__":
    unittest.main()
