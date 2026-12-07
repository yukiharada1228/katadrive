#!/usr/bin/env python3
"""E23-05 spike: round trip of the requirements-v0 registry through ReqIF.

Experimental code for Issue E23-05 (#114). Not product code; nothing in the
repository depends on it. See spikes/e23-05-requirements-interop/README.md.

Subcommands
-----------
normalize            registry YAML -> normalized JSON (baseline for diffs)
to-sdoc              registry YAML -> StrictDoc SDoc with a custom grammar
from-strictdoc-json  StrictDoc JSON export -> normalized registry JSON
read-reqif           any ReqIF file -> normalized registry JSON (stdlib reader,
                     no StrictDoc; stands in for "another tool reads it")
write-reqif          registry YAML -> ReqIF written with the stdlib (stands in
                     for "another tool exported it")
compare              original vs recovered normalized JSON -> per-field report

The field mapping ("kd-p0") is the same in every direction:

  requirements-v0              SDoc field / ReqIF LONG-NAME
  id                           UID / ReqIF.ForeignID
  statement                    STATEMENT / ReqIF.Text
  parent                       PARENT_ID
  version                      VERSION
  status                       STATUS
  statement_sha256             STATEMENT_SHA256
  verification.text            VERIFICATION
  verification.methods         VERIFICATION_METHODS (", "-joined)
  source.path/section/table    SOURCE_PATH / SOURCE_SECTION / SOURCE_TABLE
  deprecated.reason/issue      DEPRECATED_REASON / DEPRECATED_ISSUE
  deprecated.superseded_by     SUPERSEDED_BY (", "-joined)
  document.title               SDoc document TITLE / ReqIF SPECIFICATION LONG-NAME

Everything else (document.id, document.source, document.source_version,
document.issue, schema, schema_version, YAML comments) has no slot in the
mapping and is expected to be lost; `compare` reports it.
"""

from __future__ import annotations

import argparse
import difflib
import hashlib
import json
import sys
import unicodedata
import xml.etree.ElementTree as ET
from pathlib import Path
from typing import Any

import yaml

REQIF_NS = "http://www.omg.org/spec/ReqIF/20110401/reqif.xsd"
XHTML_NS = "http://www.w3.org/1999/xhtml"
N = "{" + REQIF_NS + "}"

# (registry path, SDoc / ReqIF name, multiline in SDoc, list-valued)
FIELD_MAP: list[tuple[str, str, bool, bool]] = [
    ("id", "UID", False, False),
    ("parent", "PARENT_ID", False, False),
    ("version", "VERSION", False, False),
    ("status", "STATUS", False, False),
    ("statement", "STATEMENT", True, False),
    ("statement_sha256", "STATEMENT_SHA256", False, False),
    ("verification.text", "VERIFICATION", True, False),
    ("verification.methods", "VERIFICATION_METHODS", False, True),
    ("source.path", "SOURCE_PATH", False, False),
    ("source.section", "SOURCE_SECTION", False, False),
    ("source.table", "SOURCE_TABLE", False, False),
    ("deprecated.reason", "DEPRECATED_REASON", True, False),
    ("deprecated.issue", "DEPRECATED_ISSUE", False, False),
    ("deprecated.superseded_by", "SUPERSEDED_BY", False, True),
]
REQIF_RESERVED = {"UID": "ReqIF.ForeignID", "STATEMENT": "ReqIF.Text"}
REQIF_TO_SDOC = {v: k for k, v in REQIF_RESERVED.items()}
LIST_SEP = ", "

DOCUMENT_FIELDS = ["schema", "schema_version", "document.id", "document.title", "document.source",
                   "document.source_version", "document.issue"]
REQUIREMENT_FIELDS = [path for path, _, _, _ in FIELD_MAP]


# --------------------------------------------------------------------------- helpers


def sha256_statement(statement: str) -> str:
    return hashlib.sha256(unicodedata.normalize("NFC", statement).encode("utf-8")).hexdigest()


def get_path(obj: dict, path: str) -> Any:
    cur: Any = obj
    for part in path.split("."):
        if not isinstance(cur, dict) or part not in cur:
            return None
        cur = cur[part]
    return cur


def set_path(obj: dict, path: str, value: Any) -> None:
    parts = path.split(".")
    cur = obj
    for part in parts[:-1]:
        cur = cur.setdefault(part, {})
    cur[parts[-1]] = value


def load_registry(path: Path) -> dict:
    data = yaml.safe_load(path.read_text(encoding="utf-8"))
    if not isinstance(data, dict) or data.get("schema") != "katadrive.requirements":
        raise SystemExit(f"{path}: not a requirements-v0 registry")
    return data


def normalize(reg: dict) -> dict:
    """Keep only the fields this spike measures, in a stable order."""
    doc: dict = {}
    for path in DOCUMENT_FIELDS:
        value = get_path(reg, path)
        if value is not None:
            set_path(doc, path, value)
    reqs = []
    for entry in reg.get("requirements", []):
        out: dict = {}
        for path in REQUIREMENT_FIELDS:
            value = get_path(entry, path)
            if value is not None:
                set_path(out, path, value)
        reqs.append(out)
    doc["requirements"] = reqs
    return doc


def dump_json(obj: Any, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, ensure_ascii=False, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def to_text(value: Any, is_list: bool) -> str:
    if is_list:
        return LIST_SEP.join(str(v) for v in value)
    return str(value)


def from_text(path: str, text: str, is_list: bool) -> Any:
    if is_list:
        return [v for v in text.split(LIST_SEP) if v != ""]
    if path == "version" and text.isdigit():
        return int(text)
    return text


# --------------------------------------------------------------------------- SDoc


def cmd_to_sdoc(args: argparse.Namespace) -> int:
    reg = load_registry(Path(args.registry))
    lines = ["[DOCUMENT]", f"TITLE: {reg['document']['title']}", "", "[GRAMMAR]", "ELEMENTS:",
             "- TAG: REQUIREMENT", "  FIELDS:"]
    for path, name, _, _ in FIELD_MAP:
        required = "True" if path in ("id", "statement") else "False"
        lines += [f"  - TITLE: {name}", "    TYPE: String", f"    REQUIRED: {required}"]
    for entry in reg["requirements"]:
        lines += ["", "[REQUIREMENT]"]
        for path, name, multiline, is_list in FIELD_MAP:
            value = get_path(entry, path)
            if value is None:
                continue
            text = to_text(value, is_list)
            if multiline:
                lines += [f"{name}: >>>", text, "<<<"]
            else:
                if "\n" in text:
                    raise SystemExit(f"{entry['id']}: single-line field {name} contains a newline")
                lines.append(f"{name}: {text}")
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return 0


def _walk_nodes(nodes: list) -> list[dict]:
    found = []
    for node in nodes:
        if node.get("_NODE_TYPE") == "REQUIREMENT":
            found.append(node)
        found += _walk_nodes(node.get("NODES", []))
    return found


def cmd_from_strictdoc_json(args: argparse.Namespace) -> int:
    data = json.loads(Path(args.index).read_text(encoding="utf-8"))
    docs = data.get("DOCUMENTS", [])
    if len(docs) != 1:
        raise SystemExit(f"expected exactly one document, found {len(docs)}")
    doc = docs[0]
    out: dict = {"document": {"title": doc.get("TITLE")}, "requirements": []}
    for node in _walk_nodes(doc.get("NODES", [])):
        entry: dict = {}
        for path, name, multiline, is_list in FIELD_MAP:
            if name not in node:
                continue
            text = node[name]
            if multiline:
                # SDoc ">>> ... <<<" always ends the value with one newline.
                text = text[:-1] if text.endswith("\n") else text
            set_path(entry, path, from_text(path, text, is_list))
        out["requirements"].append(entry)
    dump_json(out, Path(args.out))
    return 0


# --------------------------------------------------------------------------- generic ReqIF


def _xhtml_text(the_value: ET.Element) -> str:
    paragraphs = [p for p in the_value.iter() if p.tag in ("{%s}p" % XHTML_NS, "p")]
    if paragraphs:
        return "\n\n".join("".join(p.itertext()) for p in paragraphs)
    return "".join(the_value.itertext()).strip()


def cmd_read_reqif(args: argparse.Namespace) -> int:
    root = ET.parse(args.reqif).getroot()
    long_names: dict[str, str] = {}
    for el in root.iter():
        if el.tag.startswith(N + "ATTRIBUTE-DEFINITION-") and el.get("IDENTIFIER"):
            long_names[el.get("IDENTIFIER")] = el.get("LONG-NAME", "")
    objects: dict[str, dict[str, str]] = {}
    unsupported: dict[str, int] = {}
    for obj in root.iter(N + "SPEC-OBJECT"):
        values: dict[str, str] = {}
        values_el = obj.find(N + "VALUES")
        for val in (list(values_el) if values_el is not None else []):
            kind = val.tag[len(N):]
            ref = val.find(N + "DEFINITION")
            ref_id = "".join(ref.itertext()).strip() if ref is not None else ""
            name = long_names.get(ref_id, ref_id)
            if kind in ("ATTRIBUTE-VALUE-STRING", "ATTRIBUTE-VALUE-INTEGER"):
                values[name] = val.get("THE-VALUE", "")
            elif kind == "ATTRIBUTE-VALUE-XHTML":
                tv = val.find(N + "THE-VALUE")
                values[name] = _xhtml_text(tv) if tv is not None else ""
            else:
                unsupported[kind] = unsupported.get(kind, 0) + 1
        objects[obj.get("IDENTIFIER")] = values
    specs = list(root.iter(N + "SPECIFICATION"))
    order: list[str] = []
    for spec in specs:
        for ref in spec.iter(N + "SPEC-OBJECT-REF"):
            order.append("".join(ref.itertext()).strip())
    out: dict = {"document": {}, "requirements": []}
    if len(specs) == 1 and specs[0].get("LONG-NAME"):
        out["document"]["title"] = specs[0].get("LONG-NAME")
    for ident in order:
        values = objects.get(ident, {})
        if not values.get("ReqIF.ForeignID") and not values.get("UID"):
            continue  # e.g. TEXT nodes
        entry: dict = {}
        for path, name, _, is_list in FIELD_MAP:
            key = REQIF_RESERVED.get(name, name)
            if key in values:
                set_path(entry, path, from_text(path, values[key], is_list))
        out["requirements"].append(entry)
    if unsupported:
        out["_unsupported_value_kinds"] = unsupported
    dump_json(out, Path(args.out))
    return 0


def cmd_write_reqif(args: argparse.Namespace) -> int:
    reg = load_registry(Path(args.registry))
    stamp = "2026-12-07T00:00:00Z"  # fixed so that the output is reproducible
    ET.register_namespace("", REQIF_NS)
    root = ET.Element(N + "REQ-IF")
    header = ET.SubElement(ET.SubElement(root, N + "THE-HEADER"), N + "REQ-IF-HEADER", IDENTIFIER="kd-header")
    ET.SubElement(header, N + "CREATION-TIME").text = stamp
    ET.SubElement(header, N + "REQ-IF-TOOL-ID").text = "katadrive-e23-05-spike"
    ET.SubElement(header, N + "REQ-IF-VERSION").text = "1.0"
    ET.SubElement(header, N + "SOURCE-TOOL-ID").text = "katadrive-e23-05-spike"
    ET.SubElement(header, N + "TITLE").text = reg["document"]["title"]
    content = ET.SubElement(ET.SubElement(root, N + "CORE-CONTENT"), N + "REQ-IF-CONTENT")
    datatypes = ET.SubElement(content, N + "DATATYPES")
    ET.SubElement(datatypes, N + "DATATYPE-DEFINITION-STRING", IDENTIFIER="kd-dt-string",
                  **{"LAST-CHANGE": stamp, "MAX-LENGTH": "10000", "LONG-NAME": "String"})
    if args.version_type == "integer":
        ET.SubElement(datatypes, N + "DATATYPE-DEFINITION-INTEGER", IDENTIFIER="kd-dt-integer",
                      **{"LAST-CHANGE": stamp, "MIN": "1", "MAX": "2147483647", "LONG-NAME": "Integer"})
    spec_types = ET.SubElement(content, N + "SPEC-TYPES")
    obj_type = ET.SubElement(spec_types, N + "SPEC-OBJECT-TYPE", IDENTIFIER="kd-type-requirement",
                             **{"LAST-CHANGE": stamp, "LONG-NAME": "REQUIREMENT"})
    attrs = ET.SubElement(obj_type, N + "SPEC-ATTRIBUTES")

    def is_int(path: str) -> bool:
        return path == "version" and args.version_type == "integer"

    for path, name, _, _ in FIELD_MAP:
        kind = "INTEGER" if is_int(path) else "STRING"
        ad = ET.SubElement(attrs, N + f"ATTRIBUTE-DEFINITION-{kind}", IDENTIFIER=f"kd-attr-{name}",
                           **{"LAST-CHANGE": stamp, "LONG-NAME": REQIF_RESERVED.get(name, name)})
        ET.SubElement(ET.SubElement(ad, N + "TYPE"), N + f"DATATYPE-DEFINITION-{kind}-REF").text = (
            "kd-dt-integer" if is_int(path) else "kd-dt-string")
    ET.SubElement(spec_types, N + "SPECIFICATION-TYPE", IDENTIFIER="kd-type-spec",
                  **{"LAST-CHANGE": stamp, "LONG-NAME": "SPECIFICATION"})
    spec_objects = ET.SubElement(content, N + "SPEC-OBJECTS")
    ET.SubElement(content, N + "SPEC-RELATIONS")
    specs = ET.SubElement(content, N + "SPECIFICATIONS")
    spec = ET.SubElement(specs, N + "SPECIFICATION", IDENTIFIER="kd-spec",
                         **{"LAST-CHANGE": stamp, "LONG-NAME": reg["document"]["title"]})
    ET.SubElement(ET.SubElement(spec, N + "TYPE"), N + "SPECIFICATION-TYPE-REF").text = "kd-type-spec"
    children = ET.SubElement(spec, N + "CHILDREN")
    for entry in reg["requirements"]:
        ident = "kd-obj-" + entry["id"]
        so = ET.SubElement(spec_objects, N + "SPEC-OBJECT", IDENTIFIER=ident, **{"LAST-CHANGE": stamp})
        values = ET.SubElement(so, N + "VALUES")
        for path, name, _, is_list in FIELD_MAP:
            value = get_path(entry, path)
            if value is None:
                continue
            kind = "INTEGER" if is_int(path) else "STRING"
            av = ET.SubElement(values, N + f"ATTRIBUTE-VALUE-{kind}", **{"THE-VALUE": to_text(value, is_list)})
            ET.SubElement(ET.SubElement(av, N + "DEFINITION"), N + f"ATTRIBUTE-DEFINITION-{kind}-REF").text = (
                f"kd-attr-{name}")
        ET.SubElement(ET.SubElement(so, N + "TYPE"), N + "SPEC-OBJECT-TYPE-REF").text = "kd-type-requirement"
        sh = ET.SubElement(children, N + "SPEC-HIERARCHY", IDENTIFIER="kd-h-" + entry["id"],
                           **{"LAST-CHANGE": stamp})
        ET.SubElement(ET.SubElement(sh, N + "OBJECT"), N + "SPEC-OBJECT-REF").text = ident
    ET.indent(root)
    out = Path(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_bytes(ET.tostring(root, encoding="UTF-8", xml_declaration=True) + b"\n")
    return 0


# --------------------------------------------------------------------------- compare


def _status(orig: Any, rec: Any) -> str:
    if orig is None and rec is None:
        return "absent"
    if orig is None:
        return "added"
    if rec is None:
        return "lost"
    if orig == rec and type(orig) is type(rec):
        return "equal"
    if str(orig) == str(rec):
        return "type-changed"
    return "changed"


def compare(orig: dict, rec: dict) -> dict:
    report: dict = {"document": {}, "requirements": {}, "entries": {}}
    for path in DOCUMENT_FIELDS:
        report["document"][path] = _status(get_path(orig, path), get_path(rec, path))
    o_ids = [e.get("id") for e in orig["requirements"]]
    r_ids = [e.get("id") for e in rec["requirements"]]
    report["entries"] = {
        "original": len(o_ids),
        "recovered": len(r_ids),
        "missing_ids": sorted(set(o_ids) - set(r_ids), key=str),
        "extra_ids": sorted(set(r_ids) - set(o_ids), key=str),
        "order_preserved": [i for i in r_ids if i in o_ids] == [i for i in o_ids if i in r_ids],
    }
    by_id = {e.get("id"): e for e in rec["requirements"]}
    for path in REQUIREMENT_FIELDS:
        counts: dict[str, int] = {}
        examples: list[dict] = []
        for o in orig["requirements"]:
            r = by_id.get(o.get("id"), {})
            st = _status(get_path(o, path), get_path(r, path))
            counts[st] = counts.get(st, 0) + 1
            if st in ("changed", "type-changed", "lost", "added") and len(examples) < 2:
                examples.append({"id": o.get("id"), "original": get_path(o, path), "recovered": get_path(r, path)})
        report["requirements"][path] = {"counts": counts, "examples": examples}
    fp_ok = 0
    for o in orig["requirements"]:
        r = by_id.get(o.get("id"), {})
        if isinstance(r.get("statement"), str) and sha256_statement(r["statement"]) == o.get("statement_sha256"):
            fp_ok += 1
    report["statement_fingerprint_matches"] = f"{fp_ok}/{len(orig['requirements'])}"
    return report


def render(label: str, report: dict) -> str:
    lines = [f"## {label}", "", f"- entries: {report['entries']}",
             f"- statement fingerprint matches original: {report['statement_fingerprint_matches']}",
             "- document fields: " + ", ".join(f"{k}={v}" for k, v in report["document"].items()), "",
             "| field | counts | example |", "|---|---|---|"]
    for path, item in report["requirements"].items():
        counts = ", ".join(f"{k}={v}" for k, v in sorted(item["counts"].items()))
        ex = json.dumps(item["examples"][0], ensure_ascii=False) if item["examples"] else ""
        lines.append(f"| {path} | {counts} | {ex} |")
    return "\n".join(lines) + "\n"


def cmd_compare(args: argparse.Namespace) -> int:
    orig = json.loads(Path(args.original).read_text(encoding="utf-8"))
    rec = json.loads(Path(args.recovered).read_text(encoding="utf-8"))
    report = compare(orig, rec)
    report["label"] = args.label
    dump_json(report, Path(args.out_prefix + ".report.json"))
    Path(args.out_prefix + ".report.md").write_text(render(args.label, report), encoding="utf-8")
    a = json.dumps(orig, ensure_ascii=False, indent=2, sort_keys=True).splitlines()
    b = json.dumps({k: v for k, v in rec.items() if not k.startswith("_")}, ensure_ascii=False, indent=2,
                   sort_keys=True).splitlines()
    diff = difflib.unified_diff(a, b, fromfile=args.original, tofile=args.recovered, lineterm="")
    Path(args.out_prefix + ".diff").write_text("\n".join(diff) + "\n", encoding="utf-8")
    sys.stdout.write(render(args.label, report))
    return 0


def cmd_normalize(args: argparse.Namespace) -> int:
    dump_json(normalize(load_registry(Path(args.registry))), Path(args.out))
    return 0


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sub = p.add_subparsers(dest="cmd", required=True)
    s = sub.add_parser("normalize")
    s.add_argument("registry")
    s.add_argument("out")
    s.set_defaults(func=cmd_normalize)
    s = sub.add_parser("to-sdoc")
    s.add_argument("registry")
    s.add_argument("out")
    s.set_defaults(func=cmd_to_sdoc)
    s = sub.add_parser("from-strictdoc-json")
    s.add_argument("index")
    s.add_argument("out")
    s.set_defaults(func=cmd_from_strictdoc_json)
    s = sub.add_parser("read-reqif")
    s.add_argument("reqif")
    s.add_argument("out")
    s.set_defaults(func=cmd_read_reqif)
    s = sub.add_parser("write-reqif")
    s.add_argument("registry")
    s.add_argument("out")
    s.add_argument("--version-type", choices=["string", "integer"], default="string")
    s.set_defaults(func=cmd_write_reqif)
    s = sub.add_parser("compare")
    s.add_argument("original")
    s.add_argument("recovered")
    s.add_argument("--label", required=True)
    s.add_argument("--out-prefix", required=True)
    s.set_defaults(func=cmd_compare)
    args = p.parse_args(argv)
    return args.func(args)


if __name__ == "__main__":
    sys.exit(main())
