#!/usr/bin/env python3
"""Reference implementation of the semantic diff rules (Issue E12-01, IMP-01).

Design: docs/architecture/semantic-diff.md
Fixtures: testdata/impact/diff-cases/

This script exists to check mechanically that the rules in semantic-diff.md are unambiguous
and that the fixture expectations follow them. It is NOT the impact engine (E12-03, tools/impact/)
and does not propagate impact (E12-02).

Usage:
    python3 scripts/impact/semantic_diff.py BASE.json HEAD.json      # print the diff document
    python3 scripts/impact/semantic_diff.py --check-cases            # compare every fixture case

Exit codes: 0 = diff produced (or all cases match), 1 = a case does not match,
2 = input error (invalid graph, mismatched schema/extractor/configuration, bad arguments).
An input error is never reported as "no change".
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO_ROOT / "scripts" / "graph"))

import check_graph  # noqa: E402  (graph-v0 checker, E11-01)

CASES_DIR = REPO_ROOT / "testdata" / "impact" / "diff-cases"
FORMAT = "katadrive.semantic-diff"
FORMAT_VERSION = "0.1.0"

# semantic-diff.md §5: node kind -> seed kinds. Function and Config are refined in seeds_for().
KIND_SEEDS = {
    "Requirement": ["requirement"],
    "DomainType": ["type"],
    "Variant": ["type"],
    "Field": ["type"],
    "Transition": ["transition"],
    "Invariant": ["invariant"],
    "Port": ["contract"],
    "Adapter": ["contract"],
    "ABI": ["abi"],
    "Test": ["test"],
    "Proof": ["proof"],
    "Artifact": ["artifact"],
    "BuildTarget": ["build"],
}
CONFIG_TOOL_ATTRIBUTES = {"toolchain"}

CONTENT_FACETS = {"fingerprint", "attributes", "origin", "analysis"}


class DiffInputError(Exception):
    def __init__(self, code: str, side: str, detail: str):
        super().__init__(f"{code} ({side}): {detail}")
        self.code = code
        self.side = side
        self.detail = detail

    def as_doc(self) -> dict:
        return {
            "error": {"code": self.code, "detail": self.detail, "side": self.side},
            "format": FORMAT,
            "format_version": FORMAT_VERSION,
        }


# ---------------------------------------------------------------------------
# Preconditions (semantic-diff.md §2)


def _load(raw: bytes, side: str, schema: dict) -> dict:
    errors = check_graph.check_document(raw, schema)
    if errors:
        codes = sorted({code for code, _ in errors})
        raise DiffInputError("D-INVALID-GRAPH", side, "graph-v0 check failed: " + ", ".join(codes))
    return check_graph.load_document(raw)


def _minor(version: str) -> tuple[str, str]:
    major, minor, _patch = version.split(".")
    return major, minor


def check_preconditions(base: dict, head: dict) -> None:
    if base["schema"] != head["schema"] or _minor(base["schema_version"]) != _minor(head["schema_version"]):
        raise DiffInputError(
            "D-SCHEMA-MISMATCH", "both",
            f"{base['schema']} {base['schema_version']} vs {head['schema']} {head['schema_version']}",
        )
    b_ext = sorted((e["id"], e["version"]) for e in base["extractors"])
    h_ext = sorted((e["id"], e["version"]) for e in head["extractors"])
    if b_ext != h_ext:
        raise DiffInputError("D-EXTRACTOR-MISMATCH", "both", f"{b_ext} vs {h_ext}")
    if base["configuration"] != head["configuration"]:
        raise DiffInputError(
            "D-CONFIG-MISMATCH", "both", f"{base['configuration']} vs {head['configuration']}"
        )


# ---------------------------------------------------------------------------
# Identity (semantic-diff.md §3)


def _split_key(node_id: str) -> tuple[str, str]:
    """Split the key of an ID into (parent path, leaf name) at the last '::' or '/'."""
    key = node_id.split(":", 1)[1]
    i = max(key.rfind("::"), key.rfind("/"))
    if i < 0:
        return "", key
    sep = 2 if key.startswith("::", i) else 1
    return key[:i], key[i + sep:]


def id_change(previous_id: str, new_id: str) -> str:
    p_parent, p_leaf = _split_key(previous_id)
    n_parent, n_leaf = _split_key(new_id)
    if p_parent == n_parent:
        return "name"
    if p_leaf == n_leaf:
        return "path"
    return "name_and_path"


def resolve_renames(base_nodes: dict, head_nodes: dict) -> tuple[dict, list[dict], dict]:
    """Return ({previous_id: new_id}, diagnostics, {previous_id: evidence}) from head `supersedes`."""
    candidates: dict[str, list[tuple[str, dict]]] = {}
    diagnostics: list[dict] = []
    for nid, node in head_nodes.items():
        for s in node.get("supersedes", []):
            prev = s["previous_id"]
            if prev not in base_nodes:
                diagnostics.append({
                    "base_id": prev, "code": "W-SUPERSEDES-UNMATCHED", "head_id": nid,
                    "detail": "previous_id is not in the base graph; the node is classified on its own",
                })
                continue
            if nid in base_nodes:
                diagnostics.append({
                    "base_id": prev, "code": "W-SUPERSEDES-TARGET-EXISTED", "head_id": nid,
                    "detail": "the new ID already exists in the base graph; previous_id is classified as removed",
                })
                continue
            candidates.setdefault(nid, []).append((prev, s["evidence"]))
    renames: dict[str, str] = {}
    evidence: dict[str, dict] = {}
    for nid, cands in candidates.items():
        if len(cands) > 1:
            for prev, _ in cands:
                diagnostics.append({
                    "base_id": prev, "code": "W-SUPERSEDES-MERGE", "head_id": nid,
                    "detail": "several base nodes are superseded by one node; no rename is confirmed",
                })
            continue
        prev, ev = cands[0]
        renames[prev] = nid
        evidence[prev] = ev
    return renames, diagnostics, evidence


# ---------------------------------------------------------------------------
# Node classification (semantic-diff.md §4) and seeds (§5)


def _loc(node: dict) -> tuple:
    loc = node.get("location")
    if loc is None:
        return (None, None)
    return (loc.get("path"), loc.get("anchor"))


def node_facets(b: dict, h: dict) -> set[str]:
    facets: set[str] = set()
    if b["fingerprint"] is not None and h["fingerprint"] is not None and b["fingerprint"] != h["fingerprint"]:
        facets.add("fingerprint")
    if b["fingerprint"] is None or h["fingerprint"] is None:
        facets.add("fingerprint_unavailable")
    if b["attributes"] != h["attributes"]:
        facets.add("attributes")
    if b["origin"] != h["origin"]:
        facets.add("origin")
    if (b["analysis"], b.get("unknown_reason")) != (h["analysis"], h.get("unknown_reason")):
        facets.add("analysis")
    if b["analysis"] == "unknown" or h["analysis"] == "unknown":
        facets.add("analysis_unknown")
    if _loc(b) != _loc(h):
        facets.add("relocated")
    return facets


def seeds_for(kind: str, cls: str, b: dict | None, h: dict | None, facets: set[str]) -> list[str]:
    if kind == "Function":
        if cls in ("added", "removed"):
            return ["function_body", "function_signature"]
        seeds = set()
        if b["attributes"].get("signature") != h["attributes"].get("signature"):
            seeds.add("function_signature")
        if facets & {"fingerprint", "fingerprint_unavailable", "analysis", "origin"}:
            seeds.add("function_body")
        if cls == "renamed":
            seeds.add("function_signature")
        if not seeds:
            # attributes other than `signature` changed: conservatively treat as a body change
            seeds.add("function_body")
        return sorted(seeds)
    if kind == "Config":
        if cls in ("added", "removed"):
            return ["config", "toolchain"]
        seeds = set()
        b_attr, h_attr = b["attributes"], h["attributes"]
        keys = set(b_attr) | set(h_attr)
        if any(b_attr.get(k) != h_attr.get(k) for k in keys & CONFIG_TOOL_ATTRIBUTES):
            seeds.add("toolchain")
        if any(b_attr.get(k) != h_attr.get(k) for k in keys - CONFIG_TOOL_ATTRIBUTES):
            seeds.add("config")
        if facets & {"fingerprint", "fingerprint_unavailable", "analysis", "origin"} and not seeds:
            seeds.add("config")
        if cls == "renamed" and not seeds:
            seeds.add("config")
        return sorted(seeds)
    return list(KIND_SEEDS[kind])


def classify_nodes(base_nodes: dict, head_nodes: dict, renames: dict, rename_ev: dict) -> list[dict]:
    entries: list[dict] = []
    rename_targets = set(renames.values())
    pairs: list[tuple[str, str, bool]] = []
    for nid in base_nodes:
        if nid in renames:
            pairs.append((nid, renames[nid], True))
        elif nid in head_nodes:
            pairs.append((nid, nid, False))
        else:
            n = base_nodes[nid]
            entries.append({
                "base_id": nid, "class": "removed", "edge_source": "base", "facets": [],
                "head_id": None, "kind": n["kind"], "seeds": seeds_for(n["kind"], "removed", n, None, set()),
            })
    for nid, n in head_nodes.items():
        if nid not in base_nodes and nid not in rename_targets:
            entries.append({
                "base_id": None, "class": "added", "edge_source": "head", "facets": [],
                "head_id": nid, "kind": n["kind"], "seeds": seeds_for(n["kind"], "added", None, n, set()),
            })
    for bid, hid, renamed in pairs:
        b, h = base_nodes[bid], head_nodes[hid]
        facets = node_facets(b, h)
        if renamed:
            cls = "renamed"
        elif facets & CONTENT_FACETS:
            cls = "changed"
        elif facets & {"fingerprint_unavailable", "analysis_unknown"}:
            cls = "unknown"
        else:
            cls = "unchanged"
        if cls == "unchanged" and "relocated" not in facets:
            continue
        entry = {
            "base_id": bid, "class": cls, "edge_source": "both", "facets": sorted(facets),
            "head_id": hid, "kind": h["kind"],
            "seeds": [] if cls == "unchanged" else seeds_for(h["kind"], cls, b, h, facets),
        }
        if renamed:
            entry["rename"] = {"evidence": rename_ev[bid], "id_change": id_change(bid, hid)}
        entries.append(entry)
    entries.sort(key=lambda e: (e["head_id"] or e["base_id"], e["base_id"] or ""))
    return entries


# ---------------------------------------------------------------------------
# Edges (semantic-diff.md §6)


def classify_edges(base: dict, head: dict, renames: dict) -> list[dict]:
    def m(nid: str) -> str:
        return renames.get(nid, nid)

    b_edges = {(e["kind"], m(e["from"]), m(e["to"])): e for e in base["edges"]}
    h_edges = {(e["kind"], e["from"], e["to"]): e for e in head["edges"]}
    out: list[dict] = []

    def ref(e: dict | None) -> dict | None:
        return None if e is None else {"from": e["from"], "kind": e["kind"], "to": e["to"]}

    for key in sorted(set(b_edges) | set(h_edges), key=lambda k: (k[1], k[0], k[2])):
        b, h = b_edges.get(key), h_edges.get(key)
        if b is None:
            cls, facets = "added", []
        elif h is None:
            cls, facets = "removed", []
        else:
            facets = []
            if b["origin"] != h["origin"]:
                facets.append("origin")
            if (b["analysis"], b.get("unknown_reason")) != (h["analysis"], h.get("unknown_reason")):
                facets.append("analysis")
            if not facets:
                continue
            cls = "changed"
        out.append({"base": ref(b), "class": cls, "facets": facets, "head": ref(h)})
    return out


def diff_gaps(base: dict, head: dict, renames: dict) -> dict:
    b = {(renames.get(g["scope"], g["scope"]), g["reason"]): g for g in base["analysis_gaps"]}
    h = {(g["scope"], g["reason"]): g for g in head["analysis_gaps"]}
    return {
        "added": [{"reason": k[1], "scope": k[0]} for k in sorted(set(h) - set(b))],
        "removed": [{"reason": b[k]["reason"], "scope": b[k]["scope"]} for k in sorted(set(b) - set(h))],
    }


# ---------------------------------------------------------------------------


def _side(doc: dict, raw: bytes) -> dict:
    return {
        "configuration": doc["configuration"],
        "extractors": [{"id": e["id"], "version": e["version"]} for e in doc["extractors"]],
        "graph_sha256": check_graph.graph_digest(raw),
        "schema": doc["schema"],
        "schema_version": doc["schema_version"],
    }


def semantic_diff(base_raw: bytes, head_raw: bytes) -> dict:
    schema = check_graph.load_schema()
    base = _load(base_raw, "base", schema)
    head = _load(head_raw, "head", schema)
    check_preconditions(base, head)
    base_nodes = {n["id"]: n for n in base["nodes"]}
    head_nodes = {n["id"]: n for n in head["nodes"]}
    renames, diagnostics, rename_ev = resolve_renames(base_nodes, head_nodes)
    nodes = classify_nodes(base_nodes, head_nodes, renames, rename_ev)
    edges = classify_edges(base, head, renames)
    config_id = head["configuration"]
    config_changed = any(
        e["class"] == "changed" and e["head_id"] == config_id for e in nodes
    )
    summary_nodes = {c: 0 for c in ("added", "changed", "removed", "renamed", "unchanged", "unknown")}
    listed = {e["base_id"] for e in nodes if e["base_id"]} | {e["head_id"] for e in nodes if e["head_id"]}
    for e in nodes:
        summary_nodes[e["class"]] += 1
    unchanged_unlisted = sum(1 for nid in base_nodes if nid in head_nodes and nid not in listed)
    summary_nodes["unchanged"] += unchanged_unlisted
    summary_edges = {c: 0 for c in ("added", "changed", "removed")}
    for e in edges:
        summary_edges[e["class"]] += 1
    diagnostics.sort(key=lambda d: (d["code"], d["head_id"] or "", d["base_id"] or ""))
    return {
        "analysis_gaps": diff_gaps(base, head, renames),
        "base": _side(base, base_raw),
        "comparability": "configuration_changed" if config_changed else "comparable",
        "diagnostics": diagnostics,
        "edges": edges,
        "format": FORMAT,
        "format_version": FORMAT_VERSION,
        "head": _side(head, head_raw),
        "nodes": nodes,
        "summary": {"edges": summary_edges, "nodes": summary_nodes},
    }


def run(base_path: Path, head_path: Path) -> tuple[int, dict]:
    try:
        return 0, semantic_diff(base_path.read_bytes(), head_path.read_bytes())
    except DiffInputError as e:
        return 2, e.as_doc()


def dumps(doc: dict) -> str:
    return json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n"


def check_cases(cases_dir: Path) -> int:
    failures = 0
    case_dirs = sorted(p for p in cases_dir.iterdir() if p.is_dir())
    if not case_dirs:
        print(f"no cases under {cases_dir}", file=sys.stderr)
        return 2
    for case in case_dirs:
        expected_raw = (case / "expected.json").read_bytes()
        expected = json.loads(expected_raw)
        code, got = run(case / "base.json", case / "head.json")
        ok = got == expected and dumps(expected).encode("utf-8") == expected_raw
        print(f"{'ok  ' if ok else 'FAIL'} {case.name} (exit {code})")
        if not ok:
            failures += 1
    print(f"{len(case_dirs) - failures}/{len(case_dirs)} cases match")
    return 0 if failures == 0 else 1


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("base", nargs="?", type=Path)
    parser.add_argument("head", nargs="?", type=Path)
    parser.add_argument("--check-cases", action="store_true", help="compare all fixtures in testdata/impact/diff-cases")
    args = parser.parse_args(argv)
    if args.check_cases:
        return check_cases(CASES_DIR)
    if args.base is None or args.head is None:
        parser.error("BASE and HEAD are required unless --check-cases is given")
    code, doc = run(args.base, args.head)
    sys.stdout.write(dumps(doc))
    return code


if __name__ == "__main__":
    sys.exit(main())
