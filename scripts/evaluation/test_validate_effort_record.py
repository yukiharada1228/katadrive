"""Self-tests for validate_effort_record.py (Issue E06-05).

Positive cases: the sample records validate. Negative cases: mutated copies of the
samples must be rejected. When the optional jsonschema package is installed, the
schema-level negatives are also checked against it so that the built-in evaluator
and a reference implementation agree.
"""

from __future__ import annotations

import copy
import json
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

import validate_effort_record as v  # noqa: E402

EXAMPLES = v.ROOT / "docs" / "evaluation" / "schemas" / "examples"
HUMAN = EXAMPLES / "effort-record.human.sample.json"
AI = EXAMPLES / "effort-record.ai.sample.json"

try:
    import jsonschema  # type: ignore[import-not-found]
except ImportError:  # pragma: no cover - optional dependency
    jsonschema = None


def _load(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


SCHEMA = _load(v.SCHEMA_PATH)
PROTOCOL = v.PROTOCOL_PATH.read_text(encoding="utf-8")
RULES = set(v.protocol_rules(PROTOCOL)[1])


def errors_of(record: dict) -> list[str]:
    return v.validate_record(record, SCHEMA, RULES)


class PositiveCases(unittest.TestCase):
    def test_samples_are_valid(self) -> None:
        for path in (HUMAN, AI):
            with self.subTest(path=path.name):
                self.assertEqual(errors_of(_load(path)), [])

    def test_cli_exit_zero_on_samples(self) -> None:
        self.assertEqual(v.main(["--check-protocol", "--summary", str(HUMAN), str(AI)]), 0)

    def test_protocol_has_start_and_end_rules_for_every_category(self) -> None:
        self.assertEqual(v.check_protocol(SCHEMA, PROTOCOL), [])
        per_category, _ = v.protocol_rules(PROTOCOL)
        for cat in SCHEMA["$defs"]["category"]["enum"]:
            with self.subTest(category=cat):
                starts, ends = per_category[cat]
                self.assertTrue(starts and ends)

    def test_summary_keeps_units_apart(self) -> None:
        self.assertIn("person-hours", v.summarize(_load(HUMAN)))
        ai_summary = v.summarize(_load(AI))
        self.assertIn("AI wall-clock hours", ai_summary)
        self.assertNotIn("person-hours", ai_summary)

    @unittest.skipIf(jsonschema is None, "jsonschema package not installed")
    def test_samples_valid_with_reference_implementation(self) -> None:
        jsonschema.Draft202012Validator.check_schema(SCHEMA)
        validator = jsonschema.Draft202012Validator(SCHEMA, format_checker=jsonschema.FormatChecker())
        for path in (HUMAN, AI):
            with self.subTest(path=path.name):
                self.assertEqual(list(validator.iter_errors(_load(path))), [])


# (name, base sample, mutation, expected substring, schema-level?)
def _drop_actor_type(r):
    del r["actor"]["actor_type"]


def _ai_without_usage(r):
    del r["ai_usage"]


def _ai_with_human_fields(r):
    r["actor"]["consent"] = {"explained": True, "obtained": True, "form_version": "consent-v1", "date": "2027-01-01"}


def _human_with_tokens(r):
    r["ai_usage"] = copy.deepcopy(_load(AI)["ai_usage"])


def _human_without_consent(r):
    del r["actor"]["consent"]


def _consent_not_obtained(r):
    r["actor"]["consent"]["obtained"] = False


def _unknown_category(r):
    r["intervals"][0]["category"] = "coffee"


def _learning_without_subject(r):
    r["intervals"][0]["category"] = "learning"


def _real_name_pseudonym(r):
    r["actor"]["pseudonym"] = "Taro Yamada"


def _absolute_path(r):
    r["evidence"]["record_md"] = "/Users/someone/record.md"


def _no_offset(r):
    r["intervals"][0]["start"] = "2027-03-02T10:01:00"


def _experiment_without_prereg(r):
    r["data_status"] = "experiment"
    r["prereg_tag"] = "none"


def _defect_without_stage(r):
    r["events"].append({"id": "V099", "type": "defect_detection", "at": r["events"][0]["at"],
                        "interval_id": "none", "catalog": "defect", "item_id": "D-01", "note": ""})


def _intervention_without_minutes(r):
    del r["events"][2]["human_minutes"]


SCHEMA_NEGATIVES = [
    ("missing actor_type", HUMAN, _drop_actor_type, "actor_type"),
    ("ai record without ai_usage", AI, _ai_without_usage, "ai_usage"),
    ("ai record with consent", AI, _ai_with_human_fields, "forbidden"),
    ("human record with ai_usage", HUMAN, _human_with_tokens, "forbidden"),
    ("human record without consent", HUMAN, _human_without_consent, "consent"),
    ("consent not obtained", HUMAN, _consent_not_obtained, "consent.obtained"),
    ("unknown category", HUMAN, _unknown_category, "coffee"),
    ("learning without subject", HUMAN, _learning_without_subject, "learning_subject"),
    ("real-name-like pseudonym", HUMAN, _real_name_pseudonym, "pseudonym"),
    ("absolute path", HUMAN, _absolute_path, "record_md"),
    ("datetime without offset", HUMAN, _no_offset, "start"),
    ("experiment without prereg tag", HUMAN, _experiment_without_prereg, "prereg_tag"),
    ("defect detection without stage", HUMAN, _defect_without_stage, "stage"),
    ("intervention without human_minutes", AI, _intervention_without_minutes, "human_minutes"),
]


def _end_before_start(r):
    r["intervals"][0]["end"] = "2027-03-02T10:00:30+09:00"


def _overlap(r):
    r["intervals"][1]["start"] = "2027-03-02T10:10:00+09:00"


def _undefined_rule(r):
    r["intervals"][0]["start_rule"] = "S-XYZ-9"


def _event_outside_interval(r):
    r["events"][1]["at"] = "2027-03-02T12:00:00+09:00"


def _missing_interval_ref(r):
    r["events"][1]["interval_id"] = "I999"


def _intervention_count_mismatch(r):
    r["ai_usage"]["intervention_count"] = 0


def _intervention_minutes_mismatch(r):
    r["ai_usage"]["intervention_human_minutes"] = 10


def _oracle_before_start(r):
    r["events"][0]["at"] = "2027-03-02T11:50:00+09:00"


def _duplicate_interval_id(r):
    r["intervals"][1]["id"] = "I001"


SEMANTIC_NEGATIVES = [
    ("end before start", HUMAN, _end_before_start, "end must be after start"),
    ("overlapping intervals", HUMAN, _overlap, "overlap"),
    ("rule not in protocol", HUMAN, _undefined_rule, "not defined in the protocol"),
    ("event outside its interval", HUMAN, _event_outside_interval, "outside interval"),
    ("event refers to missing interval", HUMAN, _missing_interval_ref, "does not exist"),
    ("intervention count mismatch", AI, _intervention_count_mismatch, "intervention_count"),
    ("intervention minutes mismatch", AI, _intervention_minutes_mismatch, "intervention_human_minutes"),
    ("task end before task start", HUMAN, _oracle_before_start, "before task_start"),
    ("duplicate interval id", HUMAN, _duplicate_interval_id, "duplicate interval id"),
]


class NegativeCases(unittest.TestCase):
    def _check(self, cases) -> None:
        for name, base, mutate, expected in cases:
            with self.subTest(case=name):
                record = _load(base)
                mutate(record)
                errs = errors_of(record)
                self.assertTrue(errs, f"{name}: expected an error")
                self.assertTrue(any(expected in e for e in errs), f"{name}: {errs}")

    def test_schema_negatives(self) -> None:
        self._check(SCHEMA_NEGATIVES)

    def test_semantic_negatives(self) -> None:
        self._check(SEMANTIC_NEGATIVES)

    @unittest.skipIf(jsonschema is None, "jsonschema package not installed")
    def test_schema_negatives_with_reference_implementation(self) -> None:
        validator = jsonschema.Draft202012Validator(SCHEMA, format_checker=jsonschema.FormatChecker())
        for name, base, mutate, _ in SCHEMA_NEGATIVES:
            with self.subTest(case=name):
                record = _load(base)
                mutate(record)
                self.assertTrue(list(validator.iter_errors(record)), name)

    def test_cli_exit_one_on_invalid_record(self) -> None:
        import tempfile
        record = _load(HUMAN)
        del record["actor"]["actor_type"]
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad.json"
            bad.write_text(json.dumps(record), encoding="utf-8")
            self.assertEqual(v.main([str(bad)]), 1)

    def test_protocol_missing_end_rule_is_reported(self) -> None:
        broken = PROTOCOL.replace("`E-TST-1`，`E-COM-1`，`E-COM-2`，`E-COM-3`", "")
        errs = v.check_protocol(SCHEMA, broken)
        self.assertTrue(any("'test_authoring' has no end rule" in e for e in errs), errs)

    def test_unsupported_schema_keyword_is_rejected(self) -> None:
        with self.assertRaises(v.InputError):
            v.schema_errors({}, {"dependentRequired": {}}, {})


if __name__ == "__main__":
    unittest.main()
