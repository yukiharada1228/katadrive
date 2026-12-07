#!/usr/bin/env python3
"""Generate the semantic diff fixtures testdata/impact/diff-cases/ (Issue E12-01, IMP-01).

Design: docs/architecture/semantic-diff.md. Each case is a pair of graph-v0 documents (base.json,
head.json) and the expected diff (expected.json). The expected diffs are written case by case in
this file from the rules of semantic-diff.md, without calling scripts/impact/semantic_diff.py;
`semantic_diff.py --check-cases` then compares the two. Fixture graphs are hand-written and do not
describe real code (the `kd-mini-domain` crate does not exist).

Usage:
    python3 scripts/impact/make_diff_cases.py              # regenerate testdata/impact/diff-cases/
    python3 scripts/impact/make_diff_cases.py --out DIR    # write elsewhere (used by the self-test)
"""
import argparse
import copy
import csv
import io
import json
import re
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts" / "graph"))
import check_graph as cg  # noqa: E402

OUT = ROOT / "testdata" / "impact" / "diff-cases"
CFG = "config:mini-host"
EXT = "fixture"
CR = "kd_mini_domain"


def fp(s):
    return cg.sha256_tag(s.encode("utf-8"))


def ev(path, anchor, method="syn"):
    return {"extractor": EXT, "method": method, "source": {"anchor": anchor, "path": path}}


def node(nid, kind, name, path, anchor, fingerprint, attributes=None, origin="extracted"):
    return {"analysis": "resolved", "attributes": attributes or {}, "fingerprint": fingerprint,
            "id": nid, "kind": kind, "location": {"anchor": anchor, "path": path},
            "name": name, "origin": origin}


SRC = "examples/mini/domain/src/lib.rs"
REQ = "requirements/mini.yaml"
CSV = "docs/requirements/mini-transitions.csv"


def edge(kind, frm, to, method="syn", path=SRC, anchor=None, origin=None):
    if origin is None:
        origin = "declared" if kind in ("implements", "verifies", "refines", "declares_transition") else "extracted"
    return {"analysis": "resolved", "config": CFG, "evidence": [ev(path, anchor or frm.split(":", 1)[1], method)],
            "from": frm, "kind": kind, "origin": origin, "to": to}


def base_graph():
    cfg_attr = {"cfg": [], "features": [], "profile": "dev", "target": "x86_64-unknown-linux-gnu", "toolchain": "1.97.1"}
    tr_attr = {"command": "CMD(100)", "decision": "ACCEPTED", "event": "TOGGLE", "guard": "ALWAYS", "machine": "mini",
               "next_state": "ON", "priority": 1, "reason": "OK", "row_id": "T-001", "state": "OFF", "updates": []}
    nodes = [
        node(CFG, "Config", "mini-host", "katadrive.toml", "mini-host", cg.sha256_tag(cg.compact_bytes(cfg_attr)), cfg_attr, "declared"),
        node("build:kd-mini-domain/lib", "BuildTarget", "kd-mini-domain (lib)", "examples/mini/domain/Cargo.toml", "kd-mini-domain",
             fp("build kd-mini-domain lib"), {"layer": "domain", "package": "kd-mini-domain", "target_kind": "lib"}),
        node(f"type:{CR}::Mode", "DomainType", "Mode", SRC, "Mode", fp("enum Mode { Off, On }")),
        node(f"variant:{CR}::Mode::Off", "Variant", "Mode::Off", SRC, "Mode::Off", fp("Off")),
        node(f"variant:{CR}::Mode::On", "Variant", "Mode::On", SRC, "Mode::On", fp("On")),
        node(f"type:{CR}::Event", "DomainType", "Event", SRC, "Event", fp("enum Event { Toggle }")),
        node(f"variant:{CR}::Event::Toggle", "Variant", "Event::Toggle", SRC, "Event::Toggle", fp("Toggle")),
        node(f"fn:{CR}::decide", "Function", "decide", SRC, "decide", fp("fn decide(mode: Mode, event: Event) -> Mode { body-v1 }"),
             {"signature": "decide(mode: Mode, event: Event) -> Mode"}),
        node("tr:mini/T-001", "Transition", "OFF --TOGGLE [ALWAYS]--> ON", CSV, "T-001",
             fp("T-001 columns v1"), tr_attr, "declared"),
        node("req:MIN-001", "Requirement", "MIN-001", "docs/planning/requirements.json", "MIN-001",
             fp("照明はOFFとONを切り替えられる"), {"text": "照明はOFFとONを切り替えられる"}, "declared"),
        node("req:MIN-001.1", "Requirement", "MIN-001.1", REQ, "MIN-001.1", fp("OFF中のTOGGLEでONになる"),
             {"text": "OFF中のTOGGLEでONになる", "verification": "遷移表の行単位テスト", "version": 1}, "declared"),
        node("test:golden/mini/S01", "Test", "S01 toggle", "testdata/golden/mini/s01-toggle.jsonl", "header", fp("s01 bytes"),
             {"format": "katadrive.golden.mini", "format_version": "1.0.0", "scenario_id": "S01"}, "declared"),
        node("port:mini/actuator-contract", "Port", "actuator contract", "docs/requirements/mini.md", "§7", fp("actuator contract v1"), {}, "declared"),
    ]
    edges = [
        edge("contains", "build:kd-mini-domain/lib", f"type:{CR}::Mode"),
        edge("contains", "build:kd-mini-domain/lib", f"type:{CR}::Event"),
        edge("contains", "build:kd-mini-domain/lib", f"fn:{CR}::decide"),
        edge("contains", f"type:{CR}::Mode", f"variant:{CR}::Mode::Off"),
        edge("contains", f"type:{CR}::Mode", f"variant:{CR}::Mode::On"),
        edge("contains", f"type:{CR}::Event", f"variant:{CR}::Event::Toggle"),
        edge("depends_on", f"fn:{CR}::decide", f"type:{CR}::Mode"),
        edge("depends_on", f"fn:{CR}::decide", f"type:{CR}::Event"),
        edge("depends_on", f"fn:{CR}::decide", "port:mini/actuator-contract"),
        edge("declares_transition", f"fn:{CR}::decide", "tr:mini/T-001", "transition-metadata"),
        edge("source_state", "tr:mini/T-001", f"variant:{CR}::Mode::Off", "transition-table", CSV, "T-001", "declared"),
        edge("target_state", "tr:mini/T-001", f"variant:{CR}::Mode::On", "transition-table", CSV, "T-001", "declared"),
        edge("triggered_by", "tr:mini/T-001", f"variant:{CR}::Event::Toggle", "transition-table", CSV, "T-001", "declared"),
        edge("implements", "tr:mini/T-001", "req:MIN-001.1", "transition-table", CSV, "T-001"),
        edge("implements", f"type:{CR}::Mode", "req:MIN-001.1", "requirement-link"),
        edge("refines", "req:MIN-001.1", "req:MIN-001", "requirement-registry", REQ, "MIN-001.1"),
        edge("verifies", "test:golden/mini/S01", "req:MIN-001.1", "golden-header", "testdata/golden/mini/s01-toggle.jsonl", "header"),
        edge("verifies", "test:golden/mini/S01", f"fn:{CR}::decide", "golden-header", "testdata/golden/mini/s01-toggle.jsonl", "header"),
    ]
    return {"analysis_gaps": [], "configuration": CFG, "edges": edges,
            "extractors": [{"id": EXT, "name": "hand-written fixture (E12-01)", "version": "0.1.0"}],
            "nodes": nodes, "schema": "katadrive.graph", "schema_version": "0.1.0"}


def normalize(g):
    g["nodes"].sort(key=lambda n: n["id"])
    g["edges"].sort(key=cg.edge_key)
    for e in g["edges"]:
        e["evidence"].sort(key=cg.evidence_key)
    g["analysis_gaps"].sort(key=lambda x: (x["scope"], x["reason"]))
    return g


def raw(g):
    return cg.canonical_bytes(normalize(g))


def find(g, nid):
    return next(n for n in g["nodes"] if n["id"] == nid)


def rename_ids(g, old, new):
    """Rename a node ID everywhere (as an extractor would after a source rename)."""
    for n in g["nodes"]:
        if n["id"] == old:
            n["id"] = new
    for e in g["edges"]:
        for k in ("from", "to"):
            if e[k] == old:
                e[k] = new
    for gap in g["analysis_gaps"]:
        if gap["scope"] == old:
            gap["scope"] = new


def side(g, r):
    return {"configuration": g["configuration"], "extractors": [{"id": e["id"], "version": e["version"]} for e in g["extractors"]],
            "graph_sha256": cg.graph_digest(r), "schema": g["schema"], "schema_version": g["schema_version"]}


def N(cls, kind, base_id, head_id, facets=(), seeds=(), edge_source=None, rename=None):
    e = {"base_id": base_id, "class": cls, "edge_source": edge_source or {"added": "head", "removed": "base"}.get(cls, "both"),
         "facets": sorted(facets), "head_id": head_id, "kind": kind, "seeds": sorted(seeds)}
    if rename:
        e["rename"] = rename
    return e


def E(cls, base, head, facets=()):
    def r(t):
        return None if t is None else {"from": t[1], "kind": t[0], "to": t[2]}
    return {"base": r(base), "class": cls, "facets": list(facets), "head": r(head)}


def expected_doc(b, braw, h, hraw, nodes=(), edges=(), gaps_added=(), gaps_removed=(), diags=(), comparability="comparable", unchanged=None):
    nodes = sorted(nodes, key=lambda e: (e["head_id"] or e["base_id"], e["base_id"] or ""))
    counts = {c: 0 for c in ("added", "changed", "removed", "renamed", "unchanged", "unknown")}
    for e in nodes:
        counts[e["class"]] += 1
    counts["unchanged"] = unchanged  # given by hand per case
    ecounts = {c: 0 for c in ("added", "changed", "removed")}
    for e in edges:
        ecounts[e["class"]] += 1
    return {"analysis_gaps": {"added": list(gaps_added), "removed": list(gaps_removed)}, "base": side(b, braw),
            "comparability": comparability, "diagnostics": list(diags),
            "edges": sorted(edges, key=lambda e: ((e["head"] or e["base"])["from"], (e["head"] or e["base"])["kind"], (e["head"] or e["base"])["to"])),
            "format": "katadrive.semantic-diff", "format_version": "0.1.0", "head": side(h, hraw), "nodes": nodes,
            "summary": {"edges": ecounts, "nodes": counts}}


def error_doc(code, sidename, detail):
    return {"error": {"code": code, "detail": detail, "side": sidename}, "format": "katadrive.semantic-diff", "format_version": "0.1.0"}


CASES = {}


def case(name, description, ac):
    def deco(f):
        CASES[name] = (description, ac, f)
        return f
    return deco


B13 = 13  # node count of the base graph

# ---------------------------------------------------------------- cases


@case("c01-identical", "同一のグラフ．全ノードのフィンガープリントが計算済みで解析済みのため，差分は空", "追加・削除・変更（なし）")
def c01():
    b = base_graph(); h = base_graph()
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, unchanged=B13)


@case("c02-node-added", "Mode に Dim バリアントを追加（contains 辺も追加）", "追加")
def c02():
    b = base_graph(); h = base_graph()
    h["nodes"].append(node(f"variant:{CR}::Mode::Dim", "Variant", "Mode::Dim", SRC, "Mode::Dim", fp("Dim")))
    find(h, f"type:{CR}::Mode")["fingerprint"] = fp("enum Mode { Off, On, Dim }")
    h["edges"].append(edge("contains", f"type:{CR}::Mode", f"variant:{CR}::Mode::Dim"))
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("added", "Variant", None, f"variant:{CR}::Mode::Dim", seeds=["type"]),
        N("changed", "DomainType", f"type:{CR}::Mode", f"type:{CR}::Mode", ["fingerprint"], ["type"]),
    ], edges=[E("added", None, ("contains", f"type:{CR}::Mode", f"variant:{CR}::Mode::Dim"))], unchanged=B13 - 1)


@case("c03-node-removed", "テスト S01 を削除．削除ノードの辺は base のグラフから取る", "削除，削除ノードは旧グラフの辺")
def c03():
    b = base_graph(); h = base_graph()
    h["nodes"] = [n for n in h["nodes"] if n["id"] != "test:golden/mini/S01"]
    h["edges"] = [e for e in h["edges"] if e["from"] != "test:golden/mini/S01"]
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("removed", "Test", "test:golden/mini/S01", None, seeds=["test"]),
    ], edges=[
        E("removed", ("verifies", "test:golden/mini/S01", f"fn:{CR}::decide"), None),
        E("removed", ("verifies", "test:golden/mini/S01", "req:MIN-001.1"), None),
    ], unchanged=B13 - 1)


@case("c04-function-body-changed", "decide の本体だけを変更（フィンガープリントだけが変わる）", "変更（関数本体）")
def c04():
    b = base_graph(); h = base_graph()
    find(h, f"fn:{CR}::decide")["fingerprint"] = fp("fn decide(mode: Mode, event: Event) -> Mode { body-v2 }")
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Function", f"fn:{CR}::decide", f"fn:{CR}::decide", ["fingerprint"], ["function_body"]),
    ], unchanged=B13 - 1)


@case("c05-function-signature-changed", "decide のシグネチャを変更（属性 signature とフィンガープリントが変わる）", "変更（関数シグネチャ）")
def c05():
    b = base_graph(); h = base_graph()
    n = find(h, f"fn:{CR}::decide")
    n["fingerprint"] = fp("fn decide(mode: Mode, event: Event, now: u32) -> Mode { body-v1 }")
    n["attributes"]["signature"] = "decide(mode: Mode, event: Event, now: u32) -> Mode"
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Function", f"fn:{CR}::decide", f"fn:{CR}::decide", ["attributes", "fingerprint"], ["function_body", "function_signature"]),
    ], unchanged=B13 - 1)


@case("c06-requirement-text-changed", "要求 MIN-001.1 の本文を変更（版も上がる）", "変更（要求）")
def c06():
    b = base_graph(); h = base_graph()
    n = find(h, "req:MIN-001.1")
    n["attributes"]["text"] = "OFF中のTOGGLEで100％のONになる"
    n["attributes"]["version"] = 2
    n["fingerprint"] = fp("OFF中のTOGGLEで100％のONになる")
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Requirement", "req:MIN-001.1", "req:MIN-001.1", ["attributes", "fingerprint"], ["requirement"]),
    ], unchanged=B13 - 1)


@case("c07-attributes-only-changed", "要求 MIN-001.1 の検証方法（フィンガープリントの入力外の属性）だけを変更", "変更（属性のみ）")
def c07():
    b = base_graph(); h = base_graph()
    find(h, "req:MIN-001.1")["attributes"]["verification"] = "遷移表の行単位テストとモデル検査"
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Requirement", "req:MIN-001.1", "req:MIN-001.1", ["attributes"], ["requirement"]),
    ], unchanged=B13 - 1)


def _rename_fn(h, new_id, new_name, supersedes):
    rename_ids(h, f"fn:{CR}::decide", new_id)
    n = find(h, new_id)
    n["name"] = new_name
    n["location"]["anchor"] = new_name
    n["attributes"]["signature"] = n["attributes"]["signature"].replace("decide", new_name, 1)
    for e in h["edges"]:
        if new_id in (e["from"], e["to"]):
            for x in e["evidence"]:
                if x["source"]["anchor"] == f"{CR}::decide":
                    x["source"]["anchor"] = new_id.split(":", 1)[1]
    if supersedes:
        n["supersedes"] = [{"evidence": ev(SRC, new_name, "rename-annotation"), "previous_id": f"fn:{CR}::decide"}]
    return n


def _all_edges_of(g, nid):
    return [(e["kind"], e["from"], e["to"]) for e in g["edges"] if nid in (e["from"], e["to"])]


@case("c08-rename-without-migration", "decide を step に改名．移行情報なし．中身が同じでも削除＋追加", "改名（移行情報なし→削除＋追加）")
def c08():
    b = base_graph(); h = base_graph()
    _rename_fn(h, f"fn:{CR}::step", "step", False)
    br, hr = raw(b), raw(h)
    old, new = f"fn:{CR}::decide", f"fn:{CR}::step"
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("removed", "Function", old, None, seeds=["function_body", "function_signature"]),
        N("added", "Function", None, new, seeds=["function_body", "function_signature"]),
    ], edges=[E("removed", t, None) for t in _all_edges_of(b, old)] + [E("added", None, t) for t in _all_edges_of(h, new)],
        unchanged=B13 - 1)


@case("c09-rename-with-supersedes", "decide を step に改名し，supersedes（rename-annotation）で旧IDを宣言．改名として確定し，辺は旧IDを新IDに読み替えて比較する", "改名（移行情報あり）")
def c09():
    b = base_graph(); h = base_graph()
    n = _rename_fn(h, f"fn:{CR}::step", "step", True)
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("renamed", "Function", f"fn:{CR}::decide", f"fn:{CR}::step", ["attributes", "relocated"], ["function_signature"],
          rename={"evidence": n["supersedes"][0]["evidence"], "id_change": "name"}),
    ], unchanged=B13 - 1)


@case("c10-move-file-same-module-path", "Mode の定義ファイルを移動（#[path] 等でモジュールのパスは同じ）．IDは同じで位置だけが変わる", "移動（モジュールのパスが同じ）")
def c10():
    b = base_graph(); h = base_graph()
    find(h, f"type:{CR}::Mode")["location"]["path"] = "examples/mini/domain/src/mode_impl.rs"
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("unchanged", "DomainType", f"type:{CR}::Mode", f"type:{CR}::Mode", ["relocated"], []),
    ], unchanged=B13)


@case("c11-move-path-changed-without-migration", "decide を logic モジュールへ移動（モジュールのパスが変わる）．移行情報なし→削除＋追加", "移動（パス変更・移行情報なし→削除＋追加）")
def c11():
    b = base_graph(); h = base_graph()
    new = f"fn:{CR}::logic::decide"
    rename_ids(h, f"fn:{CR}::decide", new)
    find(h, new)["location"]["path"] = "examples/mini/domain/src/logic.rs"
    br, hr = raw(b), raw(h)
    old = f"fn:{CR}::decide"
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("removed", "Function", old, None, seeds=["function_body", "function_signature"]),
        N("added", "Function", None, new, seeds=["function_body", "function_signature"]),
    ], edges=[E("removed", t, None) for t in _all_edges_of(b, old)] + [E("added", None, t) for t in _all_edges_of(h, new)],
        unchanged=B13 - 1)


@case("c12-move-with-supersedes", "decide を logic モジュールへ移動し supersedes を宣言．改名（id_change=path）として確定", "移動（移行情報あり）")
def c12():
    b = base_graph(); h = base_graph()
    new = f"fn:{CR}::logic::decide"
    rename_ids(h, f"fn:{CR}::decide", new)
    n = find(h, new)
    n["location"]["path"] = "examples/mini/domain/src/logic.rs"
    n["supersedes"] = [{"evidence": ev("examples/mini/domain/src/logic.rs", "decide", "rename-annotation"), "previous_id": f"fn:{CR}::decide"}]
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("renamed", "Function", f"fn:{CR}::decide", new, ["relocated"], ["function_signature"],
          rename={"evidence": n["supersedes"][0]["evidence"], "id_change": "path"}),
    ], unchanged=B13 - 1)


@case("c13-fingerprint-unavailable", "Port のフィンガープリントが両方で null（未計算）．他に変化がなくても unchanged にしない", "未解析（fingerprint null）")
def c13():
    b = base_graph(); h = base_graph()
    find(b, "port:mini/actuator-contract")["fingerprint"] = None
    find(h, "port:mini/actuator-contract")["fingerprint"] = None
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("unknown", "Port", "port:mini/actuator-contract", "port:mini/actuator-contract", ["fingerprint_unavailable"], ["contract"]),
    ], unchanged=B13 - 1)


@case("c14-analysis-became-unknown", "head で decide が解析範囲外（not_analyzed）になり，解析範囲 analysis_gaps が追加された", "変更（解析状態）・解析範囲の差分")
def c14():
    b = base_graph(); h = base_graph()
    n = find(h, f"fn:{CR}::decide")
    n["analysis"] = "unknown"; n["unknown_reason"] = "not_analyzed"; n["fingerprint"] = None
    h["analysis_gaps"].append({"config": CFG, "detail": "excluded from the run", "reason": "not_analyzed", "scope": f"fn:{CR}::decide"})
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Function", f"fn:{CR}::decide", f"fn:{CR}::decide", ["analysis", "analysis_unknown", "fingerprint_unavailable"], ["function_body"]),
    ], gaps_added=[{"reason": "not_analyzed", "scope": f"fn:{CR}::decide"}], unchanged=B13 - 1)


def _cfg_change(h, **attrs):
    n = find(h, CFG)
    n["attributes"].update(attrs)
    n["fingerprint"] = cg.sha256_tag(cg.compact_bytes(n["attributes"]))


@case("c15-configuration-changed", "同じ構成ID（config:mini-host）で feature を追加．構成差分として comparability=configuration_changed", "構成差分（構成の中身）")
def c15():
    b = base_graph(); h = base_graph()
    _cfg_change(h, features=["welcome"])
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Config", CFG, CFG, ["attributes", "fingerprint"], ["config"]),
    ], comparability="configuration_changed", unchanged=B13 - 1)


@case("c16-toolchain-changed", "同じ構成IDでツールチェーンの版だけを変更．種は toolchain（依存ツール）", "構成差分（依存ツール）")
def c16():
    b = base_graph(); h = base_graph()
    _cfg_change(h, toolchain="1.98.0")
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Config", CFG, CFG, ["attributes", "fingerprint"], ["toolchain"]),
    ], comparability="configuration_changed", unchanged=B13 - 1)


@case("c17-configuration-id-mismatch", "base と head の構成IDが異なる（別の構成の比較）．差分を作らず入力エラー", "構成差分（構成ID不一致→入力エラー）")
def c17():
    b = base_graph(); h = base_graph()
    new = "config:mini-target"
    rename_ids(h, CFG, new)
    h["configuration"] = new
    for e in h["edges"]:
        e["config"] = new
    return b, h, error_doc("D-CONFIG-MISMATCH", "both", f"{CFG} vs {new}")


@case("c18-extractor-version-mismatch", "head の抽出器の版が異なる．フィンガープリントを比較できないため入力エラー", "前提条件（抽出器の版）")
def c18():
    b = base_graph(); h = base_graph()
    h["extractors"][0]["version"] = "0.2.0"
    return b, h, error_doc("D-EXTRACTOR-MISMATCH", "both", "[('fixture', '0.1.0')] vs [('fixture', '0.2.0')]")


@case("c19-invalid-head-graph", "head が graph-v0 の整合性検査に通らない（存在しないノードへの辺）．差分を作らず入力エラー", "前提条件（壊れたグラフ）")
def c19():
    b = base_graph(); h = base_graph()
    h["edges"].append(edge("depends_on", f"fn:{CR}::decide", f"type:{CR}::Missing"))
    return b, h, error_doc("D-INVALID-GRAPH", "head", "graph-v0 check failed: E-DANGLING")


@case("c20-edge-removed-only", "Mode → MIN-001.1 の implements 辺だけを削除（ノードは変わらない）", "変更（辺のみ）")
def c20():
    b = base_graph(); h = base_graph()
    h["edges"] = [e for e in h["edges"] if not (e["kind"] == "implements" and e["from"] == f"type:{CR}::Mode")]
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, edges=[
        E("removed", ("implements", f"type:{CR}::Mode", "req:MIN-001.1"), None),
    ], unchanged=B13)


@case("c21-edge-analysis-changed", "decide → Event の depends_on 辺が head で unknown（path_unresolved）になった", "変更（辺の解析状態）")
def c21():
    b = base_graph(); h = base_graph()
    for e in h["edges"]:
        if e["kind"] == "depends_on" and e["to"] == f"type:{CR}::Event":
            e["analysis"] = "unknown"; e["unknown_reason"] = "path_unresolved"
    br, hr = raw(b), raw(h)
    t = ("depends_on", f"fn:{CR}::decide", f"type:{CR}::Event")
    return b, h, expected_doc(b, br, h, hr, edges=[E("changed", t, t, ["analysis"])], unchanged=B13)


@case("c22-supersedes-unmatched", "head の新ノードの supersedes が base にないIDを指す．改名は確定せず追加として扱い，警告を出す", "改名（移行情報の照合失敗）")
def c22():
    b = base_graph(); h = base_graph()
    n = node(f"fn:{CR}::reset", "Function", "reset", SRC, "reset", fp("fn reset() {}"), {"signature": "reset() -> Mode"})
    n["supersedes"] = [{"evidence": ev(SRC, "reset", "rename-annotation"), "previous_id": f"fn:{CR}::clear"}]
    h["nodes"].append(n)
    h["edges"].append(edge("contains", "build:kd-mini-domain/lib", f"fn:{CR}::reset"))
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("added", "Function", None, f"fn:{CR}::reset", seeds=["function_body", "function_signature"]),
    ], edges=[E("added", None, ("contains", "build:kd-mini-domain/lib", f"fn:{CR}::reset"))], diags=[
        {"base_id": f"fn:{CR}::clear", "code": "W-SUPERSEDES-UNMATCHED", "detail": "previous_id is not in the base graph; the node is classified on its own", "head_id": f"fn:{CR}::reset"},
    ], unchanged=B13)


def _two_fn_base():
    b = base_graph()
    for name in ("on_enter", "on_exit"):
        b["nodes"].append(node(f"fn:{CR}::{name}", "Function", name, SRC, name, fp(f"fn {name}() {{}}"), {"signature": f"{name}()"}))
        b["edges"].append(edge("contains", "build:kd-mini-domain/lib", f"fn:{CR}::{name}"))
    return b


@case("c23-supersedes-merge", "on_enter と on_exit を on_change に統合し，両方を supersedes で宣言．1対1でないため改名は確定せず，削除2件＋追加1件と警告", "改名（統合は確定しない）")
def c23():
    b = _two_fn_base(); h = _two_fn_base()
    h["nodes"] = [n for n in h["nodes"] if n["id"] not in (f"fn:{CR}::on_enter", f"fn:{CR}::on_exit")]
    h["edges"] = [e for e in h["edges"] if e["to"] not in (f"fn:{CR}::on_enter", f"fn:{CR}::on_exit")]
    n = node(f"fn:{CR}::on_change", "Function", "on_change", SRC, "on_change", fp("fn on_change() {}"), {"signature": "on_change()"})
    n["supersedes"] = [{"evidence": ev(SRC, "on_change", "rename-annotation"), "previous_id": f"fn:{CR}::on_enter"},
                       {"evidence": ev(SRC, "on_change", "rename-annotation"), "previous_id": f"fn:{CR}::on_exit"}]
    h["nodes"].append(n)
    h["edges"].append(edge("contains", "build:kd-mini-domain/lib", f"fn:{CR}::on_change"))
    br, hr = raw(b), raw(h)
    fs = ["function_body", "function_signature"]
    d = "several base nodes are superseded by one node; no rename is confirmed"
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("added", "Function", None, f"fn:{CR}::on_change", seeds=fs),
        N("removed", "Function", f"fn:{CR}::on_enter", None, seeds=fs),
        N("removed", "Function", f"fn:{CR}::on_exit", None, seeds=fs),
    ], edges=[
        E("added", None, ("contains", "build:kd-mini-domain/lib", f"fn:{CR}::on_change")),
        E("removed", ("contains", "build:kd-mini-domain/lib", f"fn:{CR}::on_enter"), None),
        E("removed", ("contains", "build:kd-mini-domain/lib", f"fn:{CR}::on_exit"), None),
    ], diags=[
        {"base_id": f"fn:{CR}::on_enter", "code": "W-SUPERSEDES-MERGE", "detail": d, "head_id": f"fn:{CR}::on_change"},
        {"base_id": f"fn:{CR}::on_exit", "code": "W-SUPERSEDES-MERGE", "detail": d, "head_id": f"fn:{CR}::on_change"},
    ], unchanged=B13)


@case("c24-supersedes-target-existed", "既存の decide が on_enter を吸収したと宣言（decide は base にも存在）．改名は確定せず on_enter は削除，decide は通常どおり比較", "改名（新IDが既存）")
def c24():
    b = _two_fn_base(); h = _two_fn_base()
    h["nodes"] = [n for n in h["nodes"] if n["id"] != f"fn:{CR}::on_enter"]
    h["edges"] = [e for e in h["edges"] if e["to"] != f"fn:{CR}::on_enter"]
    n = find(h, f"fn:{CR}::decide")
    n["supersedes"] = [{"evidence": ev(SRC, "decide", "rename-annotation"), "previous_id": f"fn:{CR}::on_enter"}]
    n["fingerprint"] = fp("fn decide(mode: Mode, event: Event) -> Mode { body-v1 + on_enter }")
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Function", f"fn:{CR}::decide", f"fn:{CR}::decide", ["fingerprint"], ["function_body"]),
        N("removed", "Function", f"fn:{CR}::on_enter", None, seeds=["function_body", "function_signature"]),
    ], edges=[E("removed", ("contains", "build:kd-mini-domain/lib", f"fn:{CR}::on_enter"), None)], diags=[
        {"base_id": f"fn:{CR}::on_enter", "code": "W-SUPERSEDES-TARGET-EXISTED", "detail": "the new ID already exists in the base graph; previous_id is classified as removed", "head_id": f"fn:{CR}::decide"},
    ], unchanged=B13 + 1 - 1)


@case("c25-id-reused", "Mode::On を削除し，別の意味の要素に同じID Mode::On を再利用（コードの名前の再利用は防げない）．同一IDのため変更として報告される（限界の記録）", "変更（ID再利用の限界）")
def c25():
    b = base_graph(); h = base_graph()
    find(h, f"variant:{CR}::Mode::On")["fingerprint"] = fp("On(Brightness)")
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, nodes=[
        N("changed", "Variant", f"variant:{CR}::Mode::On", f"variant:{CR}::Mode::On", ["fingerprint"], ["type"]),
    ], unchanged=B13 - 1)


@case("c26-schema-patch-differs", "head の schema_version が 0.1.1（PATCHだけが異なる）．比較できる", "前提条件（スキーマ版のPATCH差）")
def c26():
    b = base_graph(); h = base_graph()
    h["schema_version"] = "0.1.1"
    br, hr = raw(b), raw(h)
    return b, h, expected_doc(b, br, h, hr, unchanged=B13)


# ---------------------------------------------------------------- T1 Welcome on the lighting sample

T1_DOC = ROOT / "docs" / "requirements" / "changes" / "t1-welcome-mode.md"
LCR = "kd_lighting_domain"
LCFG = "config:lighting-host"
LCSV = "docs/requirements/lighting-transitions.csv"


def _t1_rows():
    text = T1_DOC.read_text(encoding="utf-8")
    block = re.search(r"<!-- patch:transitions:begin -->\n```csv\n(.*?)```", text, re.S).group(1)
    return list(csv.DictReader(io.StringIO(block)))


def _t1_reqs(tag):
    text = T1_DOC.read_text(encoding="utf-8")
    block = re.search(rf"<!-- patch:requirements:{tag}:begin -->\n(.*?)<!-- patch:requirements:{tag}:end -->", text, re.S).group(1)
    out = {}
    for line in block.splitlines():
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) == 3 and re.fullmatch(r"LGT-\d{3}\.\d+", cells[0]):
            out[cells[0]] = (cells[1], cells[2])
    return out


def lev(method, path, anchor):
    return {"extractor": "handwritten", "method": method, "source": {"anchor": anchor, "path": path}}


def ledge(kind, frm, to, evs):
    return {"analysis": "resolved", "config": LCFG, "evidence": evs, "from": frm, "kind": kind, "origin": "declared", "to": to}


@case("c90-t1-welcome-lighting", "照明例題の手書きサンプル（E11-01）を base とし，T1 Welcomeモード追加の要求差分（docs/requirements/changes/t1-welcome-mode.md）を反映した head を手で作った机上の差分分類（Issue E12-01のVerification Plan）", "検証計画（Welcome追加の机上分類）")
def c90():
    b = json.loads((ROOT / "testdata" / "graph" / "lighting-sample.json").read_text(encoding="utf-8"))
    h = copy.deepcopy(b)
    added_nodes, changed_nodes, added_edges = [], [], []
    # variants WELCOME / REQ_WELCOME (design-time nodes, same shape as the existing ones)
    for typ, var, anchor in (("Mode", "Welcome", "§1"), ("Event", "ReqWelcome", "§2")):
        nid = f"variant:{LCR}::{typ}::{var}"
        h["nodes"].append({"analysis": "unknown", "attributes": {}, "fingerprint": None, "id": nid, "kind": "Variant",
                           "location": {"anchor": anchor, "path": "docs/adr/0008-state-model.md"}, "name": f"{typ}::{var}",
                           "origin": "declared", "unknown_reason": "not_yet_defined"})
        e = ledge("contains", f"type:{LCR}::{typ}", nid, [lev("design-document", "docs/adr/0008-state-model.md", anchor)])
        h["edges"].append(e)
        added_nodes.append(("Variant", nid)); added_edges.append(("contains", f"type:{LCR}::{typ}", nid))
    # requirements: added and changed (registry statements and verification from the T1 document)
    for rid, (text, ver) in _t1_reqs("add").items():
        nid = f"req:{rid}"
        h["nodes"].append({"analysis": "resolved", "attributes": {"text": text, "verification": ver, "version": 1},
                           "fingerprint": cg.requirement_fingerprint(text), "id": nid, "kind": "Requirement",
                           "location": {"anchor": rid, "path": "requirements/lighting.yaml"}, "name": rid, "origin": "declared"})
        parent = f"req:{rid.split('.')[0]}"
        h["edges"].append(ledge("refines", nid, parent, [lev("requirement-registry", "requirements/lighting.yaml", rid)]))
        added_nodes.append(("Requirement", nid)); added_edges.append(("refines", nid, parent))
    for rid, (text, ver) in _t1_reqs("change").items():
        n = find(h, f"req:{rid}")
        n["attributes"].update({"text": text, "verification": ver, "version": n["attributes"]["version"] + 1})
        n["fingerprint"] = cg.requirement_fingerprint(text)
        changed_nodes.append(("Requirement", n["id"], ["attributes", "fingerprint"], ["requirement"]))
    # transitions T-101..T-122
    smap = dict(cg.STATE_VARIANTS, WELCOME="Welcome"); emap = dict(cg.EVENT_VARIANTS, REQ_WELCOME="ReqWelcome")
    for row in _t1_rows():
        rid = row["row_id"]; nid = f"tr:lighting/{rid}"
        attrs = {"command": row["command"], "decision": row["decision"], "event": row["event"], "guard": row["guard"],
                 "machine": "lighting", "next_state": row["next_state"], "priority": int(row["priority"]), "reason": row["reason"],
                 "row_id": rid, "state": row["state"], "updates": [] if row["updates"] == "-" else row["updates"].split(";")}
        h["nodes"].append({"analysis": "resolved", "attributes": attrs,
                           "fingerprint": cg.sha256_tag(cg.compact_bytes({c: row[c] for c in cg.TRANSITION_FP_COLUMNS})),
                           "id": nid, "kind": "Transition", "location": {"anchor": rid, "path": LCSV},
                           "name": f"{row['state']} --{row['event']} [{row['guard']}]--> {row['next_state']}", "origin": "declared"})
        added_nodes.append(("Transition", nid))
        tt = lev("transition-table", LCSV, rid)
        for kind, to, evs in (
            ("source_state", f"variant:{LCR}::Mode::{smap[row['state']]}", [lev("design-document", "docs/adr/0008-state-model.md", "§1"), tt]),
            ("target_state", f"variant:{LCR}::Mode::{smap[row['next_state']]}", [lev("design-document", "docs/adr/0008-state-model.md", "§1"), tt]),
            ("triggered_by", f"variant:{LCR}::Event::{emap[row['event']]}", [lev("design-document", "docs/adr/0008-state-model.md", "§2"), tt]),
        ):
            h["edges"].append(ledge(kind, nid, to, evs)); added_edges.append((kind, nid, to))
        for r in row["requirements"].split(";"):
            h["edges"].append(ledge("implements", nid, f"req:{r}", [tt])); added_edges.append(("implements", nid, f"req:{r}"))
        h["edges"].append(ledge("declares_transition", f"fn:{LCR}::decide", nid, [lev("design-document", "docs/adr/0008-state-model.md", "§3 D-5")]))
        added_edges.append(("declares_transition", f"fn:{LCR}::decide", nid))
    br, hr = raw(b), raw(h)
    # Expected: added/changed from the change list above; every other node whose fingerprint is null or whose
    # analysis is unknown on either side is `unknown` (graph.md §5.2: null is not "no change").
    entries = [N("added", k, None, nid, seeds=[{"Variant": "type", "Requirement": "requirement", "Transition": "transition"}[k]]) for k, nid in added_nodes]
    entries += [N("changed", k, nid, nid, f, s) for k, nid, f, s in changed_nodes]
    touched = {e["head_id"] for e in entries}
    seeds = {"DomainType": ["type"], "Variant": ["type"], "Field": ["type"], "Function": ["function_body"], "Invariant": ["invariant"],
             "Port": ["contract"], "Adapter": ["contract"], "ABI": ["abi"], "BuildTarget": ["build"]}
    unchanged = 0
    for n in b["nodes"]:
        if n["id"] in touched:
            continue
        f = []
        if n["fingerprint"] is None:
            f.append("fingerprint_unavailable")
        if n["analysis"] == "unknown":
            f.append("analysis_unknown")
        if f:
            entries.append(N("unknown", n["kind"], n["id"], n["id"], f, seeds[n["kind"]]))
        else:
            unchanged += 1
    return b, h, expected_doc(b, br, h, hr, nodes=entries, edges=[E("added", None, t) for t in added_edges], unchanged=unchanged)


# ---------------------------------------------------------------- write


def write_json(path, doc):
    path.write_text(json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n", encoding="utf-8")


def main(argv=None):
    global OUT
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--out", type=Path, default=OUT)
    parser.add_argument("--index", action="store_true", help="print the case table (Markdown) for the README")
    args = parser.parse_args(argv)
    OUT = args.out
    if OUT.exists():
        for p in OUT.iterdir():
            if p.is_dir():
                shutil.rmtree(p)
    OUT.mkdir(parents=True, exist_ok=True)
    index = []
    for name, (desc, ac, f) in CASES.items():
        b, h, exp = f()
        d = OUT / name
        d.mkdir()
        (d / "base.json").write_bytes(raw(b))
        (d / "head.json").write_bytes(raw(h))
        write_json(d / "expected.json", exp)
        index.append((name, desc, ac, exp))
    if args.index:
        for name, desc, ac, exp in index:
            res = exp["error"]["code"] if "error" in exp else exp["comparability"]
            print(f"| `{name}` | {ac} | {desc} | {res} |")
    return 0


if __name__ == "__main__":
    sys.exit(main())
