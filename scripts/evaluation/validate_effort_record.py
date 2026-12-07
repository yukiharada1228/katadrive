#!/usr/bin/env python3
"""Validate effort and event records (Issue E06-05, EXP-03 / EXP-02).

Checks performed for each record file given on the command line:
  1. JSON Schema validation against docs/evaluation/schemas/effort-record.schema.json.
     The schema is evaluated by a small built-in evaluator that supports only the
     keywords the schema uses; an unsupported keyword is reported as an error so the
     schema cannot silently rely on something this script ignores.
  2. Semantic checks that JSON Schema cannot express (section 7.3 of
     docs/evaluation/measurement-protocol.md): end after start, no overlapping
     intervals within a session, unique IDs, event references, event time inside
     its interval, rule IDs defined in the protocol, intervention totals.
  3. With --check-protocol: every category in the schema has at least one start
     rule and one end rule in the protocol document, and the rule IDs are unique.

With --summary, prints per-category totals. Human records are summed as
person-hours; AI records as wall-clock hours. The two are never added together.

With --with-jsonschema, additionally validates with the third-party `jsonschema`
package when it is installed (cross-check of the built-in evaluator). It is
optional; the CI job uses only the standard library.

Exit codes: 0 = all records valid, 1 = validation errors, 2 = unreadable input.
Uses only the standard library.

Usage:
    python3 scripts/evaluation/validate_effort_record.py [--check-protocol] [--summary] FILE...
"""

from __future__ import annotations

import argparse
import datetime as dt
import json
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
SCHEMA_PATH = ROOT / "docs" / "evaluation" / "schemas" / "effort-record.schema.json"
PROTOCOL_PATH = ROOT / "docs" / "evaluation" / "measurement-protocol.md"

ANNOTATION_KEYWORDS = {"$schema", "$id", "title", "description", "$comment", "$defs", "default", "examples"}
SUPPORTED_KEYWORDS = ANNOTATION_KEYWORDS | {
    "$ref", "type", "const", "enum", "required", "properties", "additionalProperties",
    "pattern", "minLength", "maxLength", "minimum", "maximum", "items", "minItems",
    "uniqueItems", "allOf", "anyOf", "oneOf", "not", "if", "then", "else", "format",
}

RULE_ID_RE = re.compile(r"`([SE]-[A-Z]{3,4}-[0-9]+)`")
CATEGORY_ROW_RE = re.compile(r"^\|\s*`([a-z_]+)`\s*\|(.*)$")
CATEGORY_TABLE_BEGIN = "<!-- categories:begin -->"
CATEGORY_TABLE_END = "<!-- categories:end -->"
RULES_BEGIN = "<!-- rules:begin -->"
RULES_END = "<!-- rules:end -->"


class InputError(Exception):
    pass


# ------------------------------------------------------------------ JSON Schema subset

def _type_ok(value: Any, name: str) -> bool:
    if name == "object":
        return isinstance(value, dict)
    if name == "array":
        return isinstance(value, list)
    if name == "string":
        return isinstance(value, str)
    if name == "boolean":
        return isinstance(value, bool)
    if name == "null":
        return value is None
    if name == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if name == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    raise InputError(f"unsupported type name in schema: {name}")


def _format_ok(value: Any, fmt: str) -> bool:
    if not isinstance(value, str):
        return True
    try:
        if fmt == "date-time":
            parsed = dt.datetime.fromisoformat(value.replace("Z", "+00:00"))
            return parsed.tzinfo is not None
        if fmt == "date":
            dt.date.fromisoformat(value)
            return True
    except ValueError:
        return False
    raise InputError(f"unsupported format in schema: {fmt}")


def _resolve(ref: str, root: dict) -> dict:
    if not ref.startswith("#/"):
        raise InputError(f"only local $ref is supported: {ref}")
    node: Any = root
    for part in ref[2:].split("/"):
        node = node[part]
    return node


def schema_errors(value: Any, schema: Any, root: dict, path: str = "$") -> list[str]:
    """Return a list of error strings; empty when value is valid."""
    if schema is True:
        return []
    if schema is False:
        return [f"{path}: not allowed"]
    unknown = set(schema) - SUPPORTED_KEYWORDS
    if unknown:
        raise InputError(f"schema keyword(s) not supported by this validator at {path}: {sorted(unknown)}")

    errors: list[str] = []
    if "$ref" in schema:
        errors += schema_errors(value, _resolve(schema["$ref"], root), root, path)
    if "type" in schema:
        names = schema["type"] if isinstance(schema["type"], list) else [schema["type"]]
        if not any(_type_ok(value, n) for n in names):
            return errors + [f"{path}: expected type {'/'.join(names)}"]
    if "const" in schema and value != schema["const"]:
        errors.append(f"{path}: must be {json.dumps(schema['const'], ensure_ascii=False)}")
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: {json.dumps(value, ensure_ascii=False)} is not one of {schema['enum']}")
    if isinstance(value, str):
        if "pattern" in schema and not re.search(schema["pattern"], value):
            errors.append(f"{path}: {value!r} does not match {schema['pattern']}")
        if "minLength" in schema and len(value) < schema["minLength"]:
            errors.append(f"{path}: shorter than {schema['minLength']}")
        if "maxLength" in schema and len(value) > schema["maxLength"]:
            errors.append(f"{path}: longer than {schema['maxLength']}")
        if "format" in schema and not _format_ok(value, schema["format"]):
            errors.append(f"{path}: {value!r} is not a valid {schema['format']}")
    if isinstance(value, (int, float)) and not isinstance(value, bool):
        if "minimum" in schema and value < schema["minimum"]:
            errors.append(f"{path}: less than {schema['minimum']}")
        if "maximum" in schema and value > schema["maximum"]:
            errors.append(f"{path}: greater than {schema['maximum']}")
    if isinstance(value, dict):
        for key in schema.get("required", []):
            if key not in value:
                errors.append(f"{path}: missing required property '{key}'")
        props = schema.get("properties", {})
        for key, sub in props.items():
            if key in value:
                errors += schema_errors(value[key], sub, root, f"{path}.{key}")
        extra = schema.get("additionalProperties", True)
        for key in value:
            if key not in props:
                if extra is False:
                    errors.append(f"{path}: additional property '{key}' is not allowed")
                elif isinstance(extra, dict):
                    errors += schema_errors(value[key], extra, root, f"{path}.{key}")
    if isinstance(value, list):
        if "minItems" in schema and len(value) < schema["minItems"]:
            errors.append(f"{path}: fewer than {schema['minItems']} items")
        if schema.get("uniqueItems"):
            seen = [json.dumps(v, sort_keys=True) for v in value]
            if len(seen) != len(set(seen)):
                errors.append(f"{path}: items are not unique")
        if "items" in schema:
            for i, item in enumerate(value):
                errors += schema_errors(item, schema["items"], root, f"{path}[{i}]")
    for sub in schema.get("allOf", []):
        errors += schema_errors(value, sub, root, path)
    if "anyOf" in schema:
        if not any(not schema_errors(value, sub, root, path) for sub in schema["anyOf"]):
            errors.append(f"{path}: does not match any allowed alternative")
    if "oneOf" in schema:
        matches = sum(1 for sub in schema["oneOf"] if not schema_errors(value, sub, root, path))
        if matches != 1:
            errors.append(f"{path}: must match exactly one alternative (matched {matches})")
    if "not" in schema and not schema_errors(value, schema["not"], root, path):
        errors.append(f"{path}: matches a forbidden combination ({json.dumps(schema['not'], ensure_ascii=False)})")
    if "if" in schema:
        if not schema_errors(value, schema["if"], root, path):
            if "then" in schema:
                errors += schema_errors(value, schema["then"], root, path)
        elif "else" in schema:
            errors += schema_errors(value, schema["else"], root, path)
    return errors


# ------------------------------------------------------------------ protocol document

def _between(text: str, begin: str, end: str) -> str:
    if begin not in text or end not in text:
        raise InputError(f"protocol document lacks marker {begin} / {end}")
    return text.split(begin, 1)[1].split(end, 1)[0]


def protocol_rules(protocol_text: str) -> tuple[dict[str, tuple[set[str], set[str]]], list[str]]:
    """Return {category: (start_rule_ids, end_rule_ids)} and all rule IDs defined in the rules table."""
    table = _between(protocol_text, CATEGORY_TABLE_BEGIN, CATEGORY_TABLE_END)
    per_category: dict[str, tuple[set[str], set[str]]] = {}
    for line in table.splitlines():
        m = CATEGORY_ROW_RE.match(line.strip())
        if not m:
            continue
        ids = RULE_ID_RE.findall(m.group(2))
        per_category[m.group(1)] = (
            {i for i in ids if i.startswith("S-")},
            {i for i in ids if i.startswith("E-")},
        )
    rules_table = _between(protocol_text, RULES_BEGIN, RULES_END)
    defined: list[str] = []
    for line in rules_table.splitlines():
        m = re.match(r"^\|\s*`([SE]-[A-Z]{3,4}-[0-9]+)`\s*\|", line.strip())
        if m:
            defined.append(m.group(1))
    return per_category, defined


def check_protocol(schema: dict, protocol_text: str) -> list[str]:
    errors: list[str] = []
    categories = schema["$defs"]["category"]["enum"]
    per_category, defined = protocol_rules(protocol_text)
    defined_set = set(defined)
    dupes = sorted({d for d in defined if defined.count(d) > 1})
    if dupes:
        errors.append(f"protocol: rule IDs defined more than once: {dupes}")
    for cat in categories:
        if cat not in per_category:
            errors.append(f"protocol: category '{cat}' has no row in the category table")
            continue
        starts, ends = per_category[cat]
        if not starts:
            errors.append(f"protocol: category '{cat}' has no start rule")
        if not ends:
            errors.append(f"protocol: category '{cat}' has no end rule")
        for rule in sorted(starts | ends):
            if rule not in defined_set:
                errors.append(f"protocol: category '{cat}' refers to undefined rule {rule}")
    for cat in per_category:
        if cat not in categories:
            errors.append(f"protocol: category '{cat}' is in the document but not in the schema")
    return errors


# ------------------------------------------------------------------ semantic checks

def _ts(value: str) -> dt.datetime:
    return dt.datetime.fromisoformat(value.replace("Z", "+00:00"))


def semantic_errors(record: dict, defined_rules: set[str] | None) -> list[str]:
    errors: list[str] = []
    intervals = record.get("intervals", [])
    events = record.get("events", [])

    ids = [iv["id"] for iv in intervals]
    if len(ids) != len(set(ids)):
        errors.append("intervals: duplicate interval id")
    ev_ids = [ev["id"] for ev in events]
    if len(ev_ids) != len(set(ev_ids)):
        errors.append("events: duplicate event id")

    by_id: dict[str, dict] = {}
    by_session: dict[str, list[dict]] = {}
    for iv in intervals:
        by_id[iv["id"]] = iv
        if _ts(iv["end"]) <= _ts(iv["start"]):
            errors.append(f"interval {iv['id']}: end must be after start")
        by_session.setdefault(iv.get("session", "main"), []).append(iv)
        if defined_rules is not None:
            for key in ("start_rule", "end_rule"):
                if iv[key] not in defined_rules:
                    errors.append(f"interval {iv['id']}: {key} {iv[key]} is not defined in the protocol")
    for session, ivs in by_session.items():
        ordered = sorted(ivs, key=lambda x: _ts(x["start"]))
        for prev, cur in zip(ordered, ordered[1:]):
            if _ts(cur["start"]) < _ts(prev["end"]):
                errors.append(f"intervals {prev['id']} and {cur['id']} overlap in session '{session}'")

    for ev in events:
        ref = ev["interval_id"]
        if ref == "none":
            continue
        iv = by_id.get(ref)
        if iv is None:
            errors.append(f"event {ev['id']}: interval {ref} does not exist")
            continue
        if not (_ts(iv["start"]) <= _ts(ev["at"]) <= _ts(iv["end"])):
            errors.append(f"event {ev['id']}: time {ev['at']} is outside interval {ref}")

    for once in ("task_start", "tests_all_passed", "oracle_matched"):
        if sum(1 for ev in events if ev["type"] == once) > 1:
            errors.append(f"events: '{once}' must occur at most once per record")
    starts = [ev for ev in events if ev["type"] == "task_start"]
    for end_type in ("tests_all_passed", "oracle_matched"):
        for ev in events:
            if ev["type"] == end_type:
                if not starts:
                    errors.append(f"event {ev['id']}: '{end_type}' requires a task_start event")
                elif _ts(ev["at"]) < _ts(starts[0]["at"]):
                    errors.append(f"event {ev['id']}: '{end_type}' is before task_start")

    interventions = [ev for ev in events if ev["type"] == "intervention"]
    usage = record.get("ai_usage")
    if usage is not None:
        if usage["intervention_count"] != len(interventions):
            errors.append(
                f"ai_usage.intervention_count={usage['intervention_count']} but "
                f"{len(interventions)} intervention events are recorded"
            )
        total = sum(ev["human_minutes"] for ev in interventions)
        if abs(total - usage["intervention_human_minutes"]) > 0.01:
            errors.append(
                f"ai_usage.intervention_human_minutes={usage['intervention_human_minutes']} but "
                f"intervention events sum to {total}"
            )
        if usage["sessions"] != max(1, len(by_session)):
            errors.append(f"ai_usage.sessions={usage['sessions']} but intervals use {len(by_session)} session(s)")
    return errors


# ------------------------------------------------------------------ summary

def summarize(record: dict) -> str:
    actor_type = record["actor"]["actor_type"]
    unit = "person-hours (人時)" if actor_type == "human" else "AI wall-clock hours (AI壁時計時間．人時ではない)"
    totals: dict[str, float] = {}
    for iv in record["intervals"]:
        hours = (_ts(iv["end"]) - _ts(iv["start"])).total_seconds() / 3600
        totals[iv["category"]] = totals.get(iv["category"], 0.0) + hours
    lines = [f"  actor_type={actor_type} unit={unit} data_status={record['data_status']}"]
    for cat in sorted(totals):
        lines.append(f"    {cat:<20} {totals[cat]:.3f}")
    lines.append(f"    {'total':<20} {sum(totals.values()):.3f}")
    if actor_type == "ai":
        usage = record["ai_usage"]
        tok = usage["tokens"]
        lines.append(
            f"    tokens input={tok['input']} output={tok['output']} source={tok['source']}; "
            f"interventions={usage['intervention_count']} human_minutes={usage['intervention_human_minutes']}"
        )
    return "\n".join(lines)


# ------------------------------------------------------------------ main

def load_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise InputError(f"{path}: cannot read JSON: {exc}") from exc


def validate_record(record: Any, schema: dict, defined_rules: set[str] | None) -> list[str]:
    errors = schema_errors(record, schema, schema)
    if errors:
        return errors  # semantic checks assume a structurally valid record
    return semantic_errors(record, defined_rules)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("files", nargs="*", type=Path)
    parser.add_argument("--schema", type=Path, default=SCHEMA_PATH)
    parser.add_argument("--protocol", type=Path, default=PROTOCOL_PATH)
    parser.add_argument("--check-protocol", action="store_true",
                        help="check that every category has start/end rules in the protocol document")
    parser.add_argument("--summary", action="store_true", help="print per-category totals")
    parser.add_argument("--with-jsonschema", action="store_true",
                        help="also validate with the optional third-party jsonschema package")
    args = parser.parse_args(argv)

    try:
        schema = load_json(args.schema)
        protocol_text = args.protocol.read_text(encoding="utf-8")
        _, defined = protocol_rules(protocol_text)
    except (InputError, OSError) as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2
    defined_rules = set(defined)

    failed = False
    if args.check_protocol:
        errs = check_protocol(schema, protocol_text)
        if errs:
            failed = True
            for e in errs:
                print(f"FAIL {e}")
        else:
            cats = schema["$defs"]["category"]["enum"]
            print(f"OK   protocol: {len(cats)} categories each have start and end rules; {len(defined)} rule IDs defined")

    validator = None
    if args.with_jsonschema:
        try:
            import jsonschema  # type: ignore[import-not-found]
        except ImportError:
            print("ERROR: --with-jsonschema requested but the jsonschema package is not installed", file=sys.stderr)
            return 2
        jsonschema.Draft202012Validator.check_schema(schema)
        validator = jsonschema.Draft202012Validator(schema, format_checker=jsonschema.FormatChecker())

    for path in args.files:
        try:
            record = load_json(path)
            errs = validate_record(record, schema, defined_rules)
        except InputError as exc:
            print(f"ERROR: {exc}", file=sys.stderr)
            return 2
        if validator is not None:
            errs += [f"jsonschema: {e.json_path}: {e.message}" for e in validator.iter_errors(record)]
        if errs:
            failed = True
            print(f"FAIL {path}")
            for e in errs:
                print(f"     {e}")
        else:
            print(f"OK   {path}")
            if args.summary:
                print(summarize(record))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
