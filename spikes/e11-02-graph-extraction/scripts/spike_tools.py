#!/usr/bin/env python3
"""Throwaway helpers for the E11-02 extraction spike (not product code).

Subcommands normalise or summarise the raw output of each extraction method
into sorted JSON with repository-relative paths, so that runs in different
directories can be compared byte for byte.
"""

import json
import re
import sys
import tomllib
from collections import Counter
from pathlib import Path


def dump(obj):
    sys.stdout.write(json.dumps(obj, sort_keys=True, indent=1, ensure_ascii=False) + "\n")


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def relpath(p, root):
    p = str(p)
    root = str(root).rstrip("/") + "/"
    return p[len(root):] if p.startswith(root) else "<outside-root>/" + Path(p).name


def cargo_meta(path):
    """cargo metadata --no-deps -> Config/BuildTarget candidates."""
    m = load(path)
    root = m["workspace_root"]
    pkgs = []
    for p in m["packages"]:
        pkg_dir = str(Path(p["manifest_path"]).parent)
        pkgs.append({
            "name": p["name"],
            "version": p["version"],
            "edition": p["edition"],
            "features": {k: sorted(v) for k, v in sorted(p["features"].items())},
            "targets": sorted(
                ({
                    "name": t["name"],
                    "kind": sorted(t["kind"]),
                    "src_path": relpath(t["src_path"], pkg_dir),
                    "required_features": t.get("required-features") or [],
                } for t in p["targets"]),
                key=lambda t: (t["kind"], t["name"]),
            ),
            "dependencies": sorted(d["name"] for d in p["dependencies"]),
        })
    nodes = []
    for p in pkgs:
        nodes.append({"id": f"crate:{p['name']}", "kind": "Crate"})
        for f in p["features"]:
            nodes.append({"id": f"config:{p['name']}/feature={f}", "kind": "Config"})
        for t in p["targets"]:
            nodes.append({"id": f"target:{p['name']}/{'+'.join(t['kind'])}:{t['name']}",
                          "kind": "BuildTarget", "src_path": t["src_path"]})
    dump({
        "method": "cargo metadata --format-version 1 --no-deps",
        "metadata_version": m["version"],
        "absolute_paths_in_raw": sum(1 for _ in re.finditer(r'"/', json.dumps(m))),
        "packages": pkgs,
        "nodes": sorted(nodes, key=lambda n: n["id"]),
    })


def manual(meta_path, syn_path):
    """Hand-written metadata cross-checked against the syn-probe output."""
    meta = tomllib.loads(Path(meta_path).read_text(encoding="utf-8"))
    syn = load(syn_path)
    known = {n["id"]: n for n in syn["nodes"]}
    errors, edges, nodes = [], [], {}

    def need(ref, where):
        if ref.startswith("req:"):
            nodes[ref] = {"id": ref, "kind": "Requirement"}
            return
        if ref not in known:
            errors.append({"kind": "missing_reference", "ref": ref, "at": where})

    for i, link in enumerate(meta.get("link", [])):
        need(link["from"], f"link[{i}]")
        need(link["to"], f"link[{i}]")
        edges.append({"from": link["from"], "to": link["to"], "kind": link["kind"],
                      "origin": "declared", "method": "manual-metadata"})

    arms = {}
    for m in syn["match_expressions"]:
        arms.setdefault(m["fn"], []).extend(m["arms"])

    seen = Counter(t["id"] for t in meta.get("transition", []))
    for tid, n in sorted(seen.items()):
        if n > 1:
            errors.append({"kind": "duplicate_id", "ref": tid, "count": n})

    for t in meta.get("transition", []):
        for key in ("function", "from", "event", "to"):
            need(t[key], t["id"])
        tag = lambda v: "::".join(v.split("::")[-2:])  # noqa: E731 Mode::Fault
        support = [a for a in arms.get(t["function"], [])
                   if tag(t["from"]).replace("::", " :: ") in a["pattern"]
                   and tag(t["event"]).replace("::", " :: ") in a["pattern"]]
        declared_cfg = t.get("cfg")
        syn_cfg = sorted({c for a in support for c in a.get("cfg", [])})
        nodes[t["id"]] = {
            "id": t["id"], "kind": "Transition",
            "syntactic_arm_found": bool(support),
            "cfg_declared": declared_cfg,
            "cfg_on_arm": syn_cfg,
        }
        if declared_cfg and not any(declared_cfg in c for c in syn_cfg):
            errors.append({"kind": "cfg_mismatch", "ref": t["id"]})
        for key, kind in (("from", "from_state"), ("event", "on_event"), ("to", "to_state")):
            edges.append({"from": t["id"], "to": t[key], "kind": kind,
                          "origin": "declared", "method": "manual-metadata"})
        edges.append({"from": t["function"], "to": t["id"], "kind": "declares_transition",
                      "origin": "declared", "method": "manual-metadata"})
        if "requirement" in t:
            need(t["requirement"], t["id"])
            edges.append({"from": t["id"], "to": t["requirement"], "kind": "implements",
                          "origin": "declared", "method": "manual-metadata"})

    key = lambda e: (e["from"], e["kind"], e["to"])  # noqa: E731
    dump({
        "method": "manual metadata + syn cross-check",
        "nodes": sorted(nodes.values(), key=lambda n: n["id"]),
        "edges": sorted(edges, key=key),
        "errors": sorted(errors, key=lambda e: json.dumps(e, sort_keys=True)),
    })
    return 1 if errors else 0


def rustdoc(path, crate_root):
    """rustdoc JSON -> what it does and does not contain for the local crate."""
    d = load(path)
    local = [i for i in d["index"].values() if i["crate_id"] == 0]
    items = []
    outside = []
    for i in local:
        if i["name"] is None:
            continue
        kind = next(iter(i["inner"]))
        span = i.get("span") or {}
        fn = span.get("filename", "")
        if fn.startswith("/"):
            outside.append(i["name"])
            fn = relpath(fn, crate_root)
        items.append({"name": i["name"], "kind": kind, "file": fn,
                      "line": (span.get("begin") or [None])[0]})
    impls = Counter()
    for i in local:
        if "impl" in i["inner"]:
            imp = i["inner"]["impl"]
            trait = (imp.get("trait") or {}).get("path", "<inherent>")
            impls["blanket" if imp.get("blanket_impl") else
                  "synthetic(auto trait)" if imp.get("is_synthetic") else trait] += 1
    traits = {}
    for i in local:
        if "trait" in i["inner"]:
            impl_for = []
            for iid in i["inner"]["trait"]["implementations"]:
                imp = d["index"][str(iid)]["inner"]["impl"]
                impl_for.append(imp["for"].get("resolved_path", {}).get("path", "?"))
            traits[i["name"]] = sorted(impl_for)
    fn_keys = sorted({k for i in local if "function" in i["inner"]
                      for k in i["inner"]["function"]})
    raw = json.dumps(d)
    dump({
        "method": "rustdoc --output-format json (-Z unstable-options)",
        "format_version": d["format_version"],
        "includes_private": d["includes_private"],
        "local_named_items": sorted(items, key=lambda x: (x["file"], x["line"] or 0, x["name"], x["kind"])),
        "local_impl_counts": dict(sorted(impls.items())),
        "trait_implementors": traits,
        "function_item_keys": fn_keys,
        "items_with_span_outside_crate_root": sorted(outside),
        "absolute_paths_in_raw": len(re.findall(r'"/[^"]+"', raw)),
    })


def scip(path):
    """scip-probe JSON -> what the SCIP index contains for the fixture."""
    s = load(path)
    syms, refs_total, refs_enclosing = {}, 0, 0
    defs = Counter()
    for doc in s["documents"]:
        for sym in doc["symbols"]:
            if not sym["symbol"].startswith("local "):
                syms.setdefault(sym["symbol"], []).append(
                    {"kind": sym["kind"], "file": doc["relative_path"],
                     "relationships": len(sym["relationships"])})
        for o in doc["occurrences"]:
            if o["symbol"].startswith("local "):
                continue
            if "Definition" in o["roles"]:
                defs[o["symbol"]] += 1
            else:
                refs_total += 1
                refs_enclosing += 1 if o["enclosing_range"] else 0
    referenced = sorted({o["symbol"] for doc in s["documents"] for o in doc["occurrences"]
                         if not o["symbol"].startswith("local ")})
    dump({
        "method": "rust-analyzer scip",
        "tool": s["tool"],
        "documents": [d["relative_path"] for d in s["documents"]],
        "symbols": {k: v for k, v in sorted(syms.items())},
        "duplicate_symbols": sorted(k for k, v in syms.items() if len(v) > 1),
        "relationships_total": sum(r["relationships"] for v in syms.values() for r in v),
        "reference_occurrences": refs_total,
        "reference_occurrences_with_enclosing_range": refs_enclosing,
        "referenced_symbols_without_document_definition": sorted(
            r for r in referenced if r not in defs),
    })


def main(argv):
    cmd, *args = argv
    if cmd == "cargo-meta":
        cargo_meta(*args)
    elif cmd == "manual":
        return manual(*args)
    elif cmd == "rustdoc":
        rustdoc(*args)
    elif cmd == "scip":
        scip(*args)
    else:
        raise SystemExit(f"unknown subcommand {cmd}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
