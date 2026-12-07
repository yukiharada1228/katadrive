#!/usr/bin/env python3
"""Check impact-v0 documents (Issue E12-03, IMP-01, EVD-01).

1. JSON Schema validation against docs/schemas/impact-v0.schema.json (Draft 2020-12).
2. Rules the schema cannot express:
   - canonical serialization (keys sorted, indent 2, trailing LF) and sorted, unique node IDs;
   - summary counts agree with the node list; `total` includes `unknown`;
   - every impacted node has one main path whose length equals its depth, that starts at the
     seed's node (or with the seed edge), follows connected edges and ends at the node;
     seed => depth 0, direct => depth 1, transitive => depth >= 2;
   - with the input graphs: every hop's edge exists in the graph it names (base edges are
     read with the confirmed renames of the diff applied);
   - `unanalyzed.nodes` lists exactly the unknown nodes, `abi_impacts` exactly the ABI nodes;
   - F1 iff input error, F4 iff unknown nodes exist, F5 iff ABI impacts exist;
   - both commits, graph hashes, schema versions, configurations and extractor versions are present.

Usage:
    python3 tools/impact/scripts/check_impact.py --cases            # every expected output in engine-cases
    python3 tools/impact/scripts/check_impact.py OUT.json [--base B.json --head H.json]

Exit codes: 0 = all documents pass, 1 = a rule is violated, 2 = usage error.
Requires jsonschema (pinned in scripts/graph/requirements.txt).
"""
import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

import jsonschema

ROOT = Path(__file__).resolve().parents[3]
SCHEMA = ROOT / "docs" / "schemas" / "impact-v0.schema.json"
CASES = ROOT / "testdata" / "impact" / "engine-cases" / "cases.json"
EDGE_RE = re.compile(r"^(\S+) -([a-z_]+)-> (\S+)$")


def canonical(doc):
    return (json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode("utf-8")


def edge_ids(graph, renames=None):
    renames = renames or {}
    m = lambda x: renames.get(x, x)  # noqa: E731
    return {f"{m(e['from'])} -{e['kind']}-> {m(e['to'])}" for e in graph["edges"]}


def check_doc(raw, validator, base=None, head=None, base_raw=None, head_raw=None):
    errs = []
    doc = json.loads(raw)
    for e in sorted(validator.iter_errors(doc), key=lambda e: list(e.absolute_path)):
        errs.append(f"schema: /{'/'.join(map(str, e.absolute_path))}: {e.message[:200]}")
    if errs:
        return errs
    if canonical(doc) != raw:
        errs.append("not in canonical serialization")
    for side, g_raw in (("base", base_raw), ("head", head_raw)):
        s = doc[side]
        if g_raw is not None and s["graph_sha256"] != hashlib.sha256(g_raw).hexdigest():
            errs.append(f"{side}.graph_sha256 is not the SHA-256 of the input graph")
    conds = {c["condition"] for c in doc["full_revalidation"]["conditions"]}
    if doc["full_revalidation"]["recommended"] != bool(conds):
        errs.append("recommended must be true exactly when a condition holds")
    if doc["status"] == "input_error":
        if conds != {"F1"} or doc["impact"] is not None:
            errs.append("input error must give F1 only and impact null")
        return errs
    for side in ("base", "head"):
        s = doc[side]
        for k in ("commit", "graph_sha256", "schema_version", "configuration", "extractors"):
            if s[k] in (None, "", []):
                errs.append(f"{side}.{k} missing")
        if s["graph_sha256"] != doc["diff"][side]["graph_sha256"]:
            errs.append(f"{side}.graph_sha256 differs from the diff")
    im = doc["impact"]
    nodes = im["nodes"]
    ids = [n["id"] for n in nodes]
    if ids != sorted(set(ids)):
        errs.append("impact.nodes not sorted by id or not unique")
    count = {c: sum(1 for n in nodes if n["classification"] == c) for c in ("seed", "direct", "transitive", "unknown")}
    sm = im["summary"]
    for c, v in count.items():
        if sm[c] != v:
            errs.append(f"summary.{c} = {sm[c]}, nodes give {v}")
    if sm["total"] != len(nodes) or sm["not_reached"] != sm["graph_nodes"] - sm["total"]:
        errs.append("summary.total / not_reached inconsistent")
    renames = {e["base_id"]: e["head_id"] for e in doc["diff"]["nodes"] if e["class"] == "renamed"}
    b_edges = edge_ids(base, renames) if base else None
    h_edges = edge_ids(head) if head else None
    for n in nodes:
        errs.extend(f"{n['id']}: {m}" for m in check_path(n, b_edges, h_edges))
    unknown_ids = [n["id"] for n in nodes if n["classification"] == "unknown"]
    if im["unanalyzed"]["nodes"] != unknown_ids:
        errs.append("unanalyzed.nodes differs from the unknown nodes")
    abi_ids = [n["id"] for n in nodes if n["kind"] == "ABI"]
    if [a["id"] for a in im["abi_impacts"]] != abi_ids:
        errs.append("abi_impacts differs from the ABI nodes of the impact set (X1)")
    if ("F4" in conds) != bool(unknown_ids):
        errs.append("F4 must hold exactly when unknown nodes exist")
    if ("F5" in conds) != bool(abi_ids):
        errs.append("F5 must hold exactly when ABI nodes are impacted")
    for key in ("related_requirements", "contract_impacts", "regeneration_candidates"):
        got = [x["id"] for x in im[key]]
        if got != sorted(got):
            errs.append(f"{key} not sorted")
    return errs


def check_path(n, b_edges, h_edges):
    errs = []
    path, hops = n["path"], n["path"]["hops"]
    if n["depth"] != len(hops):
        errs.append(f"depth {n['depth']} != {len(hops)} hops")
    cls = n["classification"]
    if cls == "seed" and (hops or path["seed"]["type"] != "node"):
        errs.append("a seed must have an empty path from a node seed")
    if cls == "direct" and len(hops) != 1:
        errs.append("a direct node must have a 1-edge path")
    if cls == "transitive" and len(hops) < 2:
        errs.append("a transitive node must have a path of 2 or more edges")
    seed = path["seed"]
    if seed["type"] == "node":
        cur = seed["head_id"] or seed["base_id"]
    elif seed["type"] == "edge":
        if not hops or hops[0]["edge"] != seed["edge"]:
            return errs + ["an edge seed must start with that edge"]
        f, _, t = EDGE_RE.match(seed["edge"]).groups()
        cur = t if hops[0]["direction"] == "reverse" else f
    else:
        cur = seed["node"]
    for h in hops:
        m = EDGE_RE.match(h["edge"])
        if not m:
            return errs + [f"bad edge id {h['edge']}"]
        f, _, t = m.groups()
        start, end = (t, f) if h["direction"] == "reverse" else (f, t)
        if start != cur:
            errs.append(f"hop {h['edge']} does not continue from {cur}")
        cur = end
        for side, edges in (("base", b_edges), ("head", h_edges)):
            if edges is not None and h["graph"] in (side, "both") and h["edge"] not in edges:
                errs.append(f"hop {h['edge']} is not in the {side} graph")
    if cur != n["id"]:
        errs.append(f"path ends at {cur}, not at the node")
    return errs


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("files", nargs="*", type=Path)
    ap.add_argument("--base", type=Path)
    ap.add_argument("--head", type=Path)
    ap.add_argument("--cases", action="store_true", help="check every expected output of engine-cases")
    args = ap.parse_args(argv)
    schema = json.loads(SCHEMA.read_text(encoding="utf-8"))
    jsonschema.Draft202012Validator.check_schema(schema)
    validator = jsonschema.Draft202012Validator(schema)
    jobs = []
    if args.cases:
        for c in json.loads(CASES.read_text(encoding="utf-8"))["cases"]:
            jobs.append((ROOT / c["expected"], ROOT / c["base"], ROOT / c["head"]))
    for f in args.files:
        jobs.append((f, args.base, args.head))
    if not jobs:
        ap.error("give FILE... or --cases")
    failed = 0
    for out, b, h in jobs:
        b_raw = b.read_bytes() if b else None
        h_raw = h.read_bytes() if h else None
        load = lambda r: json.loads(r) if r else None  # noqa: E731
        try:
            base, head = load(b_raw), load(h_raw)
        except json.JSONDecodeError:
            base = head = None  # invalid input graphs (input-error cases)
        errs = check_doc(out.read_bytes(), validator, base, head, b_raw, h_raw)
        name = out.relative_to(ROOT) if out.is_absolute() and ROOT in out.parents else out
        print(f"{'ok  ' if not errs else 'FAIL'} {name}")
        for e in errs[:20]:
            print(f"     {e}")
        failed += bool(errs)
    print(f"{len(jobs) - failed}/{len(jobs)} documents pass")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
