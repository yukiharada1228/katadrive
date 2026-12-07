#!/usr/bin/env python3
"""Generate the input graphs and the case list of testdata/impact/engine-cases/ (Issue E12-03).

The impact engine (tools/impact, kd-impact) is checked on
- every semantic-diff fixture of E12-01 (testdata/impact/diff-cases/, used as they are), and
- the extra graph pairs written here: the synthetic examples S5', S7, S8 and S9 and the
  development task T2 of docs/architecture/impact-propagation.md §11, plus cases for node kinds
  and edge states that the diff fixtures do not contain (Port/Adapter, Artifact, Proof,
  relocation, inferred edge, FFI edge, removal with callers).

The graphs are hand-written and describe no real code (`kd-mini-domain` does not exist). They are
built from the base graph of scripts/impact/make_diff_cases.py (E12-01) and checked with the
graph-v0 checker. Expected outputs (expected/*.json) are produced by kd-impact and reviewed;
the hand-written expectations (expectations.json) are independent of the engine.

Usage:
    python3 tools/impact/scripts/make_engine_inputs.py          # regenerate inputs/ and cases.json
    python3 tools/impact/scripts/make_engine_inputs.py --check  # fail if the files differ
"""
import argparse
import copy
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts" / "impact"))
sys.path.insert(0, str(ROOT / "scripts" / "graph"))
import check_graph as cg  # noqa: E402
import make_diff_cases as md  # noqa: E402  (E12-01 generator; only its helpers are used)

OUT = ROOT / "testdata" / "impact" / "engine-cases"
DIFF_CASES = "testdata/impact/diff-cases"
CR = md.CR
DECIDE = f"fn:{CR}::decide"
HELPER = f"fn:{CR}::helper"
ABI = "abi:mini/c-api"
PORT = "port:mini/actuator-contract"
ADAPTER = "adapter:mini_host::ActuatorDriver"
ARTIFACT = "artifact:trace-matrix/mini"
PROOF = f"proof:{CR}::proofs::decide_total"
S02 = "test:golden/mini/S02"
HOST_SRC = "examples/mini/host/src/main.rs"

# Placeholder commits. The graphs are hand-written and were not extracted from any commit,
# so the values only exercise the commit fields of impact-v0 (README.md of engine-cases).
BASE_COMMIT = "1" * 40
HEAD_COMMIT = "2" * 40


def check(g, name):
    errors = cg.check_document(md.raw(g), cg.load_schema())
    if errors:
        raise SystemExit(f"{name}: generated graph is not valid graph-v0: {errors}")


def refp(g, nid, text):
    md.find(g, nid)["fingerprint"] = md.fp(text)


def with_abi(g, binds_unknown=None):
    """S7/S8 base (impact-propagation.md §11.1): ABI node bound to decide, implementing MIN-001.1,
    verified by golden S02."""
    g["nodes"].append(md.node(ABI, "ABI", "kd_mini_decide", "examples/mini/include/kd_mini.h", "kd_mini_decide",
                              md.fp("kd_mini_decide(uint8_t, uint8_t) -> uint8_t"), {}, "declared"))
    g["nodes"].append(md.node(S02, "Test", "S02 c-abi", "testdata/golden/mini/s02-c-abi.jsonl", "header", md.fp("s02 bytes"),
                              {"format": "katadrive.golden.mini", "format_version": "1.0.0", "scenario_id": "S02"}, "declared"))
    binds = md.edge("binds", ABI, DECIDE, "specification-document", "examples/mini/include/kd_mini.h", "kd_mini_decide", "declared")
    if binds_unknown:
        binds["analysis"] = "unknown"
        binds["unknown_reason"] = binds_unknown
    g["edges"].append(binds)
    g["edges"].append(md.edge("implements", ABI, "req:MIN-001.1", "requirement-link", "examples/mini/include/kd_mini.h", "kd_mini_decide"))
    g["edges"].append(md.edge("verifies", S02, ABI, "golden-header", "testdata/golden/mini/s02-c-abi.jsonl", "header"))
    return g


def with_helper(g, origin="extracted"):
    """S9 base: decide calls helper."""
    g["nodes"].append(md.node(HELPER, "Function", "helper", md.SRC, "helper", md.fp("fn helper(x: u8) -> u8 { body-v1 }"),
                              {"signature": "helper(x: u8) -> u8"}))
    g["edges"].append(md.edge("contains", "build:kd-mini-domain/lib", HELPER))
    g["edges"].append(md.edge("depends_on", DECIDE, HELPER, "syn-name-match" if origin == "inferred" else "syn", origin=origin))
    return g


def with_contract_kinds(g):
    """Adapter bound to the Port, an Artifact generated from MIN-001.1 and T-001, a Proof of decide."""
    g["nodes"].append(md.node(ADAPTER, "Adapter", "ActuatorDriver", HOST_SRC, "mini_host::ActuatorDriver", md.fp("struct ActuatorDriver v1")))
    g["nodes"].append(md.node(ARTIFACT, "Artifact", "mini trace matrix", "generated/mini/trace-matrix.md", None,
                              md.fp("trace matrix bytes v1"), {"generator": "kd-generate", "generator_version": "0.1.0"}))
    md.find(g, ARTIFACT)["location"] = {"path": "generated/mini/trace-matrix.md"}
    g["nodes"].append(md.node(PROOF, "Proof", "decide_total", md.SRC, "proofs::decide_total", md.fp("proof decide_total v1")))
    g["edges"].append(md.edge("binds", ADAPTER, PORT, "syn", HOST_SRC, "mini_host::ActuatorDriver"))
    for to in ("req:MIN-001.1", "tr:mini/T-001"):
        g["edges"].append(md.edge("generated_from", ARTIFACT, to, "artifact-provenance", "generated/mini/trace-matrix.md", "header"))
    g["edges"].append(md.edge("verifies", PROOF, DECIDE, "syn", md.SRC, "proofs::decide_total"))
    return g


def t2_head(base):
    """T2 (impact-propagation.md §11.1): docs/requirements/changes/t2-brightness-limit.md §2.5 applied to
    LGT-002.1 (text, verification, version 2, fingerprint) and LGT-002.2 (verification only)."""
    h = copy.deepcopy(base)
    r1 = md.find(h, "req:LGT-002.1")
    assert r1["fingerprint"] == md.fp(r1["attributes"]["text"]), "fingerprint convention of the sample"
    text = "要求輝度が0〜80の整数のときだけ受理し，81以上はERROR（INVALID_BRIGHTNESS）とし状態を変えない"
    r1["attributes"] = {"text": text, "verification": "境界値テスト（0，80，81，100，101）と入力全域（言語間境界では0〜255の全値）の検査",
                        "version": 2}
    r1["fingerprint"] = md.fp(text)
    r2 = md.find(h, "req:LGT-002.2")
    r2["attributes"]["verification"] = "境界値テストで81→ERRORを確認．コードレビュー"
    return h


def pairs():
    """name -> (description, acceptance aspect, base graph, head graph)."""
    out = {}

    b = md.base_graph(); h = md.base_graph(); refp(h, f"type:{CR}::Event", "enum Event { Toggle } v2")
    out["s05p-resolved-callee-type-changed"] = ("§11.2 S5'．c21と同じ辺が解決済みのまま，Eventの中身だけが変わる（非縮小性の比較対象）", "変更・伝播", b, h)

    b = with_abi(md.base_graph()); h = with_abi(md.base_graph()); refp(h, ABI, "kd_mini_decide v2")
    out["s07-abi-changed"] = ("§11.2 S7．ABIノードのフィンガープリントだけが変わる（FFI変更の負例）", "ABI影響", b, h)

    b = with_abi(md.base_graph()); h = with_abi(md.base_graph()); refp(h, DECIDE, "fn decide(mode: Mode, event: Event) -> Mode { body-v2 }")
    out["s08-abi-bound-function-changed"] = ("§11.2 S8．ABIに接続した関数の本体が変わる（E-BND-RでABIに届く）", "ABI影響", b, h)

    b = with_helper(md.base_graph()); h = with_helper(md.base_graph()); refp(h, HELPER, "fn helper(x: u8) -> u8 { body-v2 }")
    out["s09-callee-function-changed"] = ("§11.2 S9．呼出し先の関数の変更が呼出し元の遷移・要求に届く（偽陰性の回帰テスト）", "変更・伝播", b, h)

    b = with_contract_kinds(md.base_graph()); h = with_contract_kinds(md.base_graph()); refp(h, PORT, "actuator contract v2")
    out["e01-port-changed"] = ("Portの変更．Adapter（E-BND-R），利用する関数（E-DEP-R3），生成物（E-GEN-R），証明（E-VER-R）に届く", "外部契約・再生成・証明", b, h)

    b = with_contract_kinds(md.base_graph()); h = with_contract_kinds(md.base_graph())
    md.find(h, "req:MIN-001.1")["location"] = {"anchor": "MIN-001.1", "path": "requirements/mini-moved.yaml"}
    out["e02-requirement-relocated"] = ("要求の位置だけが変わる（unchanged＋relocated）．生成物だけを再生成候補にし，要求自体は影響集合に入れない", "位置だけの変化", b, h)

    b = with_helper(md.base_graph(), "inferred"); h = with_helper(md.base_graph(), "inferred"); refp(h, HELPER, "fn helper(x: u8) -> u8 { body-v2 }")
    out["e03-inferred-edge"] = ("inferredの辺（decide→helper）の先の変更．辿るが分類はunknown（C4）", "推定辺", b, h)

    b = with_abi(md.base_graph(), "ffi"); h = with_abi(md.base_graph(), "ffi")
    refp(h, DECIDE, "fn decide(mode: Mode, event: Event) -> Mode { body-v2 }")
    out["e04-ffi-unknown-edge"] = ("ABIからdecideへのbinds辺がunknown（ffi）．decideの変更でABIにunknownとして届き，FFI辺を外部契約影響に挙げる", "ABI影響・unknown辺", b, h)

    b = with_helper(md.base_graph()); h = md.base_graph()
    out["e05-function-removed"] = ("呼ばれていた関数helperの削除．呼出し元はbaseの辺でだけ届く", "削除", b, h)

    base = json.loads((ROOT / DIFF_CASES / "c90-t1-welcome-lighting" / "base.json").read_text(encoding="utf-8"))
    out["t2-brightness-limit"] = ("§11.4 T2．照明例題のサンプルにT2の要求差分（LGT-002.1・LGT-002.2）を反映", "開発用タスク", base, t2_head(base))
    return out


DIFF_CASE_ASPECTS = {
    "c01-identical": "差分なし", "c02-node-added": "追加", "c03-node-removed": "削除",
    "c04-function-body-changed": "変更", "c05-function-signature-changed": "変更", "c06-requirement-text-changed": "変更",
    "c07-attributes-only-changed": "変更", "c08-rename-without-migration": "改名（削除＋追加）",
    "c09-rename-with-supersedes": "改名", "c10-move-file-same-module-path": "位置だけの変化",
    "c11-move-path-changed-without-migration": "移動（削除＋追加）", "c12-move-with-supersedes": "移動",
    "c13-fingerprint-unavailable": "未解析", "c14-analysis-became-unknown": "未解析・解析範囲",
    "c15-configuration-changed": "構成差分", "c16-toolchain-changed": "構成差分",
    "c17-configuration-id-mismatch": "入力エラー", "c18-extractor-version-mismatch": "入力エラー",
    "c19-invalid-head-graph": "入力エラー", "c20-edge-removed-only": "辺の削除", "c21-edge-analysis-changed": "unknown辺",
    "c22-supersedes-unmatched": "改名（警告）", "c23-supersedes-merge": "改名（警告）",
    "c24-supersedes-target-existed": "改名（警告）", "c25-id-reused": "変更", "c26-schema-patch-differs": "前提条件",
    "c90-t1-welcome-lighting": "開発用タスク",
}


def build():
    files = {}
    cases = []
    for name in sorted(DIFF_CASE_ASPECTS):
        d = f"{DIFF_CASES}/{name}"
        cases.append({"name": name, "aspect": DIFF_CASE_ASPECTS[name], "base": f"{d}/base.json", "head": f"{d}/head.json",
                      "description": "E12-01の差分fixture（そのまま使う）"})
    for name, (desc, aspect, b, h) in pairs().items():
        for side, g in (("base", b), ("head", h)):
            check(g, f"{name}/{side}")
            files[f"inputs/{name}/{side}.json"] = md.raw(g)
        cases.append({"name": name, "aspect": aspect, "base": f"testdata/impact/engine-cases/inputs/{name}/base.json",
                      "head": f"testdata/impact/engine-cases/inputs/{name}/head.json", "description": desc})
    for c in cases:
        c["base_commit"] = BASE_COMMIT
        c["head_commit"] = HEAD_COMMIT
        c["expected"] = f"testdata/impact/engine-cases/expected/{c['name']}.json"
    cases.sort(key=lambda c: c["name"])
    doc = {"cases": cases, "format": "katadrive.impact-engine-cases", "format_version": "0.1.0"}
    files["cases.json"] = (json.dumps(doc, ensure_ascii=False, sort_keys=True, indent=2) + "\n").encode("utf-8")
    return files


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="compare with the stored files instead of writing")
    args = parser.parse_args(argv)
    files = build()
    bad = 0
    for rel, data in sorted(files.items()):
        path = OUT / rel
        if args.check:
            if not path.exists() or path.read_bytes() != data:
                print(f"differs: {path.relative_to(ROOT)}")
                bad += 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(data)
    if args.check:
        print(f"{len(files) - bad}/{len(files)} generated files match")
        return 1 if bad else 0
    print(f"wrote {len(files)} files under {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
