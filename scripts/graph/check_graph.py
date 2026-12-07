#!/usr/bin/env python3
"""graph-v0 文書の検査（Issue E11-01，要求ID GRF-01・GRF-02）．

スキーマ設計の段階で，手書きサンプルと負例が設計どおりに受理・拒否されることを確かめるための検査器．
グラフコア（正規化・決定的シリアライズ・整合性検証の本実装）はE11-03が `tools/graph/` に作る．
本スクリプトはその代わりではなく，`docs/architecture/graph.md` §8 の規則を機械的に確かめる参照実装である．

検査内容（エラーコードは graph.md §8 の表と同じ）:
  E-PARSE         JSONとして読めない．重複キー・浮動小数点数・NaN を含む
  E-SCHEMA        docs/schemas/graph-v0.schema.json に違反する（辺以外）
  E-INVALID-EDGE  辺がスキーマに違反する（未知の辺種別・許容されない始点/終点・信頼区分）
  E-DUP-NODE      ノードIDが重複する
  E-DUP-EDGE      (kind, from, to) が重複する
  E-DANGLING      辺・解析範囲・構成が存在しないノードを参照する
  E-CONFIG        辺・解析範囲の構成が文書の configuration と異なる
  E-EXTRACTOR     根拠が未宣言の抽出器を参照する．抽出器IDが重複する
  E-SELF-LOOP     depends_on 以外の辺が自己ループである
  E-STRUCTURE     contains・refines が循環する．contains の親が2つ以上ある
  E-GAP           analysis=unknown のノードが解析範囲（analysis_gaps）で覆われていない
  E-SUPERSEDES    移行情報が不正（旧IDが同じ文書に残る・種別の接頭辞が違う・同じ旧IDを2回引き継ぐ）
  E-ORDER         配列が正規順序でない
  E-NONCANONICAL  バイト列が正規シリアライズと一致しない
  E-NFC           文字列がUnicode NFCでない

--lighting を付けると，照明例題の要求レジストリ（requirements/lighting.yaml，ADR-0012）・遷移表・
ゴールデン入力列のヘッダと突き合わせ，
サンプルグラフが全要求・全遷移・全テストを含み，フィンガープリントと宣言の辺が一致することも検査する（E-COVERAGE）．

終了コード: 0 = 合格，1 = 不合格，2 = 引数・ファイル・依存ライブラリの誤り．
依存: jsonschema，PyYAML（--lighting のみ）．scripts/graph/requirements.txt で版とハッシュを固定する．
"""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
import re
import sys
import unicodedata
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
SCHEMA_PATH = REPO_ROOT / "docs" / "schemas" / "graph-v0.schema.json"
DEFAULT_SAMPLE = REPO_ROOT / "testdata" / "graph" / "lighting-sample.json"
LIGHTING_REGISTRY = REPO_ROOT / "requirements" / "lighting.yaml"
LIGHTING_CSV = REPO_ROOT / "docs" / "requirements" / "lighting-transitions.csv"
REQUIREMENTS_JSON = REPO_ROOT / "docs" / "planning" / "requirements.json"
GOLDEN_DIR = REPO_ROOT / "testdata" / "golden"

# Transition fingerprint input: the CSV cells of these columns (row_id and requirements excluded;
# identity is the row_id and requirement links are edges). graph.md §5.
TRANSITION_FP_COLUMNS = [
    "state", "event", "priority", "guard", "decision",
    "next_state", "updates", "command", "reason",
]

# Mapping from the transition table vocabulary to the design-time Rust variants (ADR-0008).
STATE_VARIANTS = {
    "OFF": "Off", "MANUAL": "Manual", "AUTO": "Auto", "FAULT": "Fault",
}
EVENT_VARIANTS = {
    "REQ_OFF": "ReqOff", "REQ_MANUAL": "ReqManual", "REQ_AUTO": "ReqAuto",
    "SAMPLE": "Sample", "INPUT_TIMEOUT": "InputTimeout", "ACK_OK": "AckOk",
    "ACK_FAIL": "AckFail", "ACK_TIMEOUT": "AckTimeout", "RESET": "Reset",
}
DOMAIN_CRATE = "kd_lighting_domain"


class GraphError(Exception):
    def __init__(self, code: str, message: str):
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message


# ---------------------------------------------------------------------------
# Canonical form (graph.md §7)


def canonical_bytes(doc: object) -> bytes:
    """Canonical on-disk serialization of a graph-v0 document."""
    return (json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode("utf-8")


def compact_bytes(obj: object) -> bytes:
    """Compact canonical JSON used as fingerprint input."""
    return json.dumps(obj, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode("utf-8")


def sha256_tag(data: bytes) -> str:
    return "sha256:" + hashlib.sha256(data).hexdigest()


def graph_digest(raw: bytes) -> str:
    """Graph document content hash referenced by impact-v0 / evidence-v0 (ADR-0007 decision 2(a)).

    Bare lowercase hex (64 digits) without the "sha256:" tag, the same notation as evidence-v0
    `$defs/sha256` (`links[].graph_sha256`, `inputs[].sha256`). graph.md section 8.
    """
    return hashlib.sha256(raw).hexdigest()


def requirement_fingerprint(text: str) -> str:
    """Requirement node fingerprint: sha256 over the NFC UTF-8 bytes of the statement (graph.md section 5.2).

    Equal to "sha256:" + statement_sha256 of the requirement registry (ADR-0012 decision 2).
    """
    return sha256_tag(unicodedata.normalize("NFC", text).encode("utf-8"))


def evidence_key(ev: dict) -> tuple:
    src = ev["source"]
    return (ev["extractor"], ev["method"], src["path"], src.get("anchor", ""), src.get("line_start", 0))


def edge_key(edge: dict) -> tuple:
    return (edge["from"], edge["kind"], edge["to"])


# ---------------------------------------------------------------------------
# Loading


def _reject_float(text: str):
    raise ValueError(f"浮動小数点数 {text} は使えない（整数のみ）")


def _reject_constant(text: str):
    raise ValueError(f"{text} は使えない")


def _no_duplicate_keys(pairs):
    obj = {}
    for key, value in pairs:
        if key in obj:
            raise ValueError(f"オブジェクトのキー '{key}' が重複している")
        obj[key] = value
    return obj


def load_document(raw: bytes) -> dict:
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError as exc:
        raise GraphError("E-PARSE", f"UTF-8でない: {exc}") from exc
    if text.startswith("﻿"):
        raise GraphError("E-PARSE", "BOMがある")
    try:
        return json.loads(
            text,
            object_pairs_hook=_no_duplicate_keys,
            parse_float=_reject_float,
            parse_constant=_reject_constant,
        )
    except ValueError as exc:
        raise GraphError("E-PARSE", str(exc)) from exc


def load_schema() -> dict:
    return json.loads(SCHEMA_PATH.read_text(encoding="utf-8"))


# ---------------------------------------------------------------------------
# Checks


def schema_errors(doc: object, schema: dict) -> list[tuple[str, str]]:
    import jsonschema  # imported lazily so that --help works without it

    validator = jsonschema.Draft202012Validator(schema)
    found = []
    for err in sorted(validator.iter_errors(doc), key=lambda e: [str(p) for p in e.absolute_path]):
        path = list(err.absolute_path)
        where = "/" + "/".join(str(p) for p in path)
        code = "E-INVALID-EDGE" if path[:1] == ["edges"] else "E-SCHEMA"
        msg = err.message
        if len(msg) > 300:
            msg = msg[:300] + "..."
        found.append((code, f"{where}: {msg}"))
    return found


def _walk_strings(obj: object, path: str):
    if isinstance(obj, str):
        yield path, obj
    elif isinstance(obj, dict):
        for k, v in obj.items():
            yield path + "/" + k, k
            yield from _walk_strings(v, path + "/" + k)
    elif isinstance(obj, list):
        for i, v in enumerate(obj):
            yield from _walk_strings(v, f"{path}/{i}")


def _find_cycle(adjacency: dict[str, list[str]]) -> list[str] | None:
    """Iterative DFS with a visited set (graph.md §6). Returns one cycle or None."""
    WHITE, GREY, BLACK = 0, 1, 2
    color: dict[str, int] = {}
    for root in sorted(adjacency):
        if color.get(root, WHITE) != WHITE:
            continue
        stack = [(root, iter(sorted(adjacency.get(root, []))))]
        path = [root]
        color[root] = GREY
        while stack:
            node, it = stack[-1]
            nxt = next(it, None)
            if nxt is None:
                color[node] = BLACK
                stack.pop()
                path.pop()
                continue
            state = color.get(nxt, WHITE)
            if state == GREY:
                return path[path.index(nxt):] + [nxt]
            if state == WHITE:
                color[nxt] = GREY
                stack.append((nxt, iter(sorted(adjacency.get(nxt, [])))))
                path.append(nxt)
    return None


def semantic_errors(doc: dict, raw: bytes) -> list[tuple[str, str]]:
    errs: list[tuple[str, str]] = []
    nodes = doc["nodes"]
    edges = doc["edges"]
    gaps = doc["analysis_gaps"]
    config = doc["configuration"]

    # E-NFC
    for path, s in _walk_strings(doc, ""):
        if not unicodedata.is_normalized("NFC", s):
            errs.append(("E-NFC", f"{path}: NFCでない文字列"))

    # E-EXTRACTOR (declarations)
    extractor_ids = [e["id"] for e in doc["extractors"]]
    seen = set()
    for eid in extractor_ids:
        if eid in seen:
            errs.append(("E-EXTRACTOR", f"抽出器ID '{eid}' が重複している"))
        seen.add(eid)

    # E-DUP-NODE
    by_id: dict[str, dict] = {}
    for i, n in enumerate(nodes):
        if n["id"] in by_id:
            errs.append(("E-DUP-NODE", f"/nodes/{i}: ノードID '{n['id']}' が重複している"))
        else:
            by_id[n["id"]] = n

    # configuration must exist
    if config not in by_id:
        errs.append(("E-DANGLING", f"/configuration: '{config}' がノードにない"))

    def check_evidence(evs: list[dict], where: str) -> None:
        for j, ev in enumerate(evs):
            if ev["extractor"] not in seen:
                errs.append(("E-EXTRACTOR", f"{where}/evidence/{j}: 未宣言の抽出器 '{ev['extractor']}'"))

    # Edges
    seen_edges: set[tuple] = set()
    contains_parent: dict[str, str] = {}
    contains_adj: dict[str, list[str]] = {}
    refines_adj: dict[str, list[str]] = {}
    for i, e in enumerate(edges):
        where = f"/edges/{i}"
        key = (e["kind"], e["from"], e["to"])
        if key in seen_edges:
            errs.append(("E-DUP-EDGE", f"{where}: 辺 {e['from']} -{e['kind']}-> {e['to']} が重複している"))
        seen_edges.add(key)
        for end in ("from", "to"):
            if e[end] not in by_id:
                errs.append(("E-DANGLING", f"{where}/{end}: '{e[end]}' がノードにない"))
        if e["config"] != config:
            errs.append(("E-CONFIG", f"{where}/config: '{e['config']}' が文書の configuration '{config}' と異なる"))
        if e["from"] == e["to"] and e["kind"] != "depends_on":
            errs.append(("E-SELF-LOOP", f"{where}: {e['kind']} の自己ループ '{e['from']}'"))
        check_evidence(e["evidence"], where)
        if e["kind"] == "contains":
            if e["to"] in contains_parent and contains_parent[e["to"]] != e["from"]:
                errs.append(("E-STRUCTURE", f"{where}: '{e['to']}' の contains の親が2つある"
                             f"（'{contains_parent[e['to']]}'，'{e['from']}'）"))
            contains_parent.setdefault(e["to"], e["from"])
            contains_adj.setdefault(e["from"], []).append(e["to"])
        elif e["kind"] == "refines":
            refines_adj.setdefault(e["from"], []).append(e["to"])

    for name, adj in (("contains", contains_adj), ("refines", refines_adj)):
        cycle = _find_cycle(adj)
        if cycle:
            errs.append(("E-STRUCTURE", f"{name} が循環している: {' -> '.join(cycle)}"))

    # Gaps
    gap_scopes = set()
    for i, g in enumerate(gaps):
        if g["scope"] not in by_id:
            errs.append(("E-DANGLING", f"/analysis_gaps/{i}/scope: '{g['scope']}' がノードにない"))
        if g["config"] != config:
            errs.append(("E-CONFIG", f"/analysis_gaps/{i}/config: '{g['config']}' が文書の configuration と異なる"))
        gap_scopes.add(g["scope"])

    # E-GAP: unknown nodes must be covered by a gap on themselves or a contains-ancestor
    for n in nodes:
        if n["analysis"] != "unknown":
            continue
        cur, visited, covered = n["id"], set(), False
        while cur is not None and cur not in visited:
            visited.add(cur)
            if cur in gap_scopes:
                covered = True
                break
            cur = contains_parent.get(cur)
        if not covered:
            errs.append(("E-GAP", f"ノード '{n['id']}' は analysis=unknown だが解析範囲で覆われていない"))

    # Supersedes
    superseded_by: dict[str, str] = {}
    for i, n in enumerate(nodes):
        for j, s in enumerate(n.get("supersedes", [])):
            where = f"/nodes/{i}/supersedes/{j}"
            prev = s["previous_id"]
            if prev in by_id:
                errs.append(("E-SUPERSEDES", f"{where}: 旧ID '{prev}' が同じ文書にノードとして残っている"))
            if prev.split(":", 1)[0] != n["id"].split(":", 1)[0]:
                errs.append(("E-SUPERSEDES", f"{where}: 旧ID '{prev}' と '{n['id']}' の種別の接頭辞が違う"))
            if prev in superseded_by:
                errs.append(("E-SUPERSEDES", f"{where}: 旧ID '{prev}' を '{superseded_by[prev]}' も引き継いでいる"))
            superseded_by.setdefault(prev, n["id"])
            check_evidence([s["evidence"]], where)

    # E-ORDER
    def check_sorted(items: list, keyf, where: str) -> None:
        keys = [keyf(x) for x in items]
        for k in range(1, len(keys)):
            if keys[k - 1] > keys[k]:
                errs.append(("E-ORDER", f"{where}: {k - 1}番目と{k}番目が正規順序でない"))
                return

    check_sorted(doc["extractors"], lambda x: x["id"], "/extractors")
    check_sorted(nodes, lambda x: x["id"], "/nodes")
    check_sorted(edges, edge_key, "/edges")
    check_sorted(gaps, lambda x: (x["scope"], x["reason"]), "/analysis_gaps")
    for i, e in enumerate(edges):
        check_sorted(e["evidence"], evidence_key, f"/edges/{i}/evidence")
    for i, n in enumerate(nodes):
        if "supersedes" in n:
            check_sorted(n["supersedes"], lambda x: x["previous_id"], f"/nodes/{i}/supersedes")
        if n["kind"] == "Config":
            for attr in ("features", "cfg"):
                vals = n["attributes"].get(attr, [])
                if list(vals) != sorted(set(vals)):
                    errs.append(("E-ORDER", f"/nodes/{i}/attributes/{attr}: 昇順で重複なしでない"))

    # E-NONCANONICAL
    if raw != canonical_bytes(doc):
        errs.append(("E-NONCANONICAL", "バイト列が正規シリアライズ（graph.md §7）と一致しない"))
    return errs


def check_document(raw: bytes, schema: dict) -> list[tuple[str, str]]:
    try:
        doc = load_document(raw)
    except GraphError as exc:
        return [(exc.code, exc.message)]
    errs = schema_errors(doc, schema)
    if errs:
        return errs
    return semantic_errors(doc, raw)


# ---------------------------------------------------------------------------
# Lighting example coverage (acceptance: sample contains all E06-01 requirements and transitions)


def lighting_sources() -> dict:
    import yaml  # imported lazily: only --lighting needs it

    registry_doc = yaml.safe_load(LIGHTING_REGISTRY.read_text(encoding="utf-8"))
    entries = registry_doc["requirements"]
    # Deprecated entries are tombstones (ADR-0012 decision 3) and must not appear as nodes.
    reqs = {r["id"]: r for r in entries if r["status"] != "deprecated"}
    deprecated = {r["id"] for r in entries if r["status"] == "deprecated"}
    with LIGHTING_CSV.open(encoding="utf-8", newline="") as f:
        rows = list(csv.DictReader(f))
    registry = json.loads(REQUIREMENTS_JSON.read_text(encoding="utf-8"))
    parents = {r["id"]: r["text"] for r in registry["requirements"]}
    golden = {}
    for path in sorted(GOLDEN_DIR.glob("*.jsonl")):
        raw = path.read_bytes()
        header = json.loads(raw.decode("utf-8").splitlines()[0])
        golden[path] = (raw, header)
    return {"reqs": reqs, "deprecated": deprecated, "rows": rows, "parents": parents, "golden": golden}


def coverage_errors(doc: dict, src: dict) -> list[tuple[str, str]]:
    errs: list[tuple[str, str]] = []

    def err(msg: str) -> None:
        errs.append(("E-COVERAGE", msg))

    nodes = {n["id"]: n for n in doc["nodes"]}
    edges: dict[tuple[str, str], set[str]] = {}
    for e in doc["edges"]:
        edges.setdefault((e["kind"], e["from"]), set()).add(e["to"])

    def targets(kind: str, frm: str) -> set[str]:
        return edges.get((kind, frm), set())

    # Requirements (registry requirements/lighting.yaml, ADR-0012) and their parents (requirements.json)
    registry_path = LIGHTING_REGISTRY.relative_to(REPO_ROOT).as_posix()
    for rid, entry in src["reqs"].items():
        nid = f"req:{rid}"
        n = nodes.get(nid)
        if n is None:
            err(f"要求 {rid} のノード {nid} がない")
            continue
        a = n["attributes"]
        if a.get("text") != entry["statement"]:
            err(f"{nid}: attributes.text がレジストリの statement と一致しない")
        if a.get("verification") != entry["verification"]["text"]:
            err(f"{nid}: attributes.verification がレジストリの verification.text と一致しない")
        if a.get("version") != entry["version"]:
            err(f"{nid}: attributes.version がレジストリの version と一致しない")
        fp = requirement_fingerprint(entry["statement"])
        if n["fingerprint"] != fp:
            err(f"{nid}: fingerprint が要求文から計算した値と一致しない")
        if fp != "sha256:" + entry["statement_sha256"]:
            err(f"{nid}: レジストリの statement_sha256 が要求文から計算した値と一致しない")
        if (n["location"] or {}).get("path") != registry_path:
            err(f"{nid}: location.path が {registry_path} でない")
        parent = rid.split(".", 1)[0]
        if targets("refines", nid) != {f"req:{parent}"}:
            err(f"{nid}: refines 辺が親要求 req:{parent} だけを指していない")
        pnode = nodes.get(f"req:{parent}")
        if pnode is None:
            err(f"親要求 req:{parent} のノードがない")
        elif pnode["attributes"].get("text") != src["parents"].get(parent):
            err(f"req:{parent}: attributes.text が requirements.json と一致しない")
        elif pnode["fingerprint"] != requirement_fingerprint(src["parents"][parent]):
            err(f"req:{parent}: fingerprint が要求文から計算した値と一致しない")
    lighting_req_nodes = {
        nid for nid in nodes
        if re.fullmatch(r"req:(LGT-\d{3}|DDD-\d{2})\.\d+", nid)
    }
    extra = lighting_req_nodes - {f"req:{r}" for r in src["reqs"]}
    for nid in sorted(extra):
        if nid[4:] in src["deprecated"]:
            err(f"{nid}: レジストリで廃止（deprecated）された要求のノード")
        else:
            err(f"{nid}: レジストリにない枝番の要求ノード")

    # Transitions (lighting-transitions.csv)
    tr_nodes = {nid for nid, n in nodes.items() if n["kind"] == "Transition"}
    expected_tr = set()
    for row in src["rows"]:
        nid = f"tr:lighting/{row['row_id']}"
        expected_tr.add(nid)
        n = nodes.get(nid)
        if n is None:
            err(f"遷移 {row['row_id']} のノード {nid} がない")
            continue
        fp = sha256_tag(compact_bytes({c: row[c] for c in TRANSITION_FP_COLUMNS}))
        if n["fingerprint"] != fp:
            err(f"{nid}: fingerprint が遷移表の行から計算した値と一致しない")
        a = n["attributes"]
        for col in ("state", "event", "guard", "decision", "next_state", "command", "reason"):
            if a.get(col) != row[col]:
                err(f"{nid}: attributes.{col} が遷移表と一致しない")
        if a.get("row_id") != row["row_id"] or a.get("priority") != int(row["priority"]):
            err(f"{nid}: attributes.row_id/priority が遷移表と一致しない")
        updates = [] if row["updates"] == "-" else row["updates"].split(";")
        if a.get("updates") != updates:
            err(f"{nid}: attributes.updates が遷移表と一致しない")
        want_reqs = {f"req:{r}" for r in row["requirements"].split(";")}
        got_reqs = {t for t in targets("implements", nid) if t.startswith("req:")}
        if got_reqs != want_reqs:
            err(f"{nid}: implements 辺 {sorted(got_reqs)} が遷移表の要求 {sorted(want_reqs)} と一致しない")
        mode = f"variant:{DOMAIN_CRATE}::Mode::"
        event = f"variant:{DOMAIN_CRATE}::Event::"
        checks = (
            ("source_state", mode + STATE_VARIANTS[row["state"]]),
            ("target_state", mode + STATE_VARIANTS[row["next_state"]]),
            ("triggered_by", event + EVENT_VARIANTS[row["event"]]),
        )
        for kind, want in checks:
            if targets(kind, nid) != {want}:
                err(f"{nid}: {kind} 辺が {want} だけを指していない")
    for nid in sorted(tr_nodes - expected_tr):
        err(f"{nid}: 遷移表にない遷移ノード")
    declared = targets("declares_transition", f"fn:{DOMAIN_CRATE}::decide")
    if declared != expected_tr:
        err("fn decide の declares_transition 辺が遷移表の全行と一致しない")

    # Tests from golden headers (ADR-0007 decision 6: headers only)
    for path, (raw, header) in src["golden"].items():
        nid = f"test:golden/lighting/{header['scenario_id']}"
        n = nodes.get(nid)
        if n is None:
            err(f"{path.name} のテストノード {nid} がない")
            continue
        if n["fingerprint"] != sha256_tag(raw):
            err(f"{nid}: fingerprint がファイルのSHA-256と一致しない")
        rel = path.relative_to(REPO_ROOT).as_posix()
        if (n["location"] or {}).get("path") != rel:
            err(f"{nid}: location.path が {rel} でない")
        want = {f"req:{r}" for r in header["requirements"]}
        got = {t for t in targets("verifies", nid) if t.startswith("req:")}
        if got != want:
            err(f"{nid}: verifies 辺 {sorted(got)} がヘッダの requirements {sorted(want)} と一致しない")
    return errs


# ---------------------------------------------------------------------------


def display(path: Path) -> str:
    """Repository-relative path for output (no absolute paths in logs)."""
    try:
        return path.resolve().relative_to(REPO_ROOT).as_posix()
    except ValueError:
        return str(path)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("paths", nargs="*", type=Path, help="検査するgraph-v0文書（既定: 照明例題のサンプル）")
    parser.add_argument("--lighting", action="store_true",
                        help="照明例題の要求レジストリ・遷移表・ゴールデン入力列との網羅性も検査する")
    parser.add_argument("--digest", action="store_true", help="合格した文書のグラフ内容ハッシュを表示する")
    args = parser.parse_args(argv)
    paths = args.paths or [DEFAULT_SAMPLE]
    try:
        import jsonschema  # noqa: F401

        if args.lighting:
            import yaml  # noqa: F401
    except ImportError as exc:
        print(f"依存ライブラリがない（{exc.name}）: "
              "python3 -m pip install --require-hashes --no-deps -r scripts/graph/requirements.txt", file=sys.stderr)
        return 2
    try:
        schema = load_schema()
        src = lighting_sources() if args.lighting else None
    except (OSError, ValueError, GraphError) as exc:
        print(f"入力の読み込みに失敗: {exc}", file=sys.stderr)
        return 2
    failed = False
    for path in paths:
        try:
            raw = path.read_bytes()
        except OSError as exc:
            print(f"{display(path)}: 読み込めない: {exc}", file=sys.stderr)
            return 2
        errs = check_document(raw, schema)
        if not errs and src is not None:
            errs = coverage_errors(json.loads(raw), src)
        if errs:
            failed = True
            for code, msg in errs:
                print(f"{display(path)}: {code}: {msg}")
        else:
            doc = json.loads(raw)
            line = (f"{display(path)}: OK（nodes={len(doc['nodes'])}, edges={len(doc['edges'])}, "
                    f"gaps={len(doc['analysis_gaps'])}）")
            if args.digest:
                line += f" digest={graph_digest(raw)}"
            print(line)
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
