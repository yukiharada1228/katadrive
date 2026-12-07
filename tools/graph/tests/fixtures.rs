//! Positive and negative fixtures (testdata/graph/) against the graph core.
//! Expected error codes come from the `expected-results.json` files next to the
//! fixtures, the same files the Python reference checker uses.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use kd_graph::json::{self, Value};
use kd_graph::{ErrorCode, NodeKind};

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(rel: &str) -> Vec<u8> {
    std::fs::read(repo().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn codes(raw: &[u8]) -> BTreeSet<&'static str> {
    match kd_graph::check_bytes(raw) {
        Ok(_) => BTreeSet::new(),
        Err(errs) => errs.iter().map(|d| d.code.as_str()).collect(),
    }
}

fn expected(dir: &str) -> Value {
    json::parse(&read(&format!("{dir}/expected-results.json"))).unwrap()
}

fn obj(v: &Value, key: &str) -> Vec<(String, String)> {
    let Value::Object(m) = v else { panic!() };
    match m.get(key) {
        Some(Value::Object(x)) => x
            .iter()
            .map(|(k, v)| match v {
                Value::Str(s) => (k.clone(), s.clone()),
                _ => panic!(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

fn list(v: &Value, key: &str) -> Vec<String> {
    let Value::Object(m) = v else { panic!() };
    match m.get(key) {
        Some(Value::Array(a)) => a
            .iter()
            .map(|x| match x {
                Value::Str(s) => s.clone(),
                _ => panic!(),
            })
            .collect(),
        _ => Vec::new(),
    }
}

const VALID: [&str; 3] = [
    "testdata/graph/lighting-sample.json",
    "testdata/graph/schema-cases/valid-all-kinds.json",
    "testdata/graph/core-cases/valid-cycles.json",
];

#[test]
fn valid_fixtures_pass_and_round_trip_byte_for_byte() {
    for rel in VALID {
        let raw = read(rel);
        let doc = kd_graph::check_bytes(&raw).unwrap_or_else(|e| panic!("{rel}: {e:?}"));
        // read -> typed document -> write gives the same bytes (lossless, canonical).
        assert!(doc.to_canonical_bytes() == raw, "{rel}: round trip differs");
        assert!(kd_graph::normalize_bytes(&raw).unwrap() == raw, "{rel}");
        assert!(kd_graph::check_document(&doc).is_ok(), "{rel}");
    }
}

#[test]
fn listed_valid_cases_pass() {
    for dir in ["testdata/graph/schema-cases", "testdata/graph/core-cases"] {
        for name in list(&expected(dir), "valid") {
            let raw = read(&format!("{dir}/{name}"));
            assert_eq!(codes(&raw), BTreeSet::new(), "{dir}/{name}");
        }
    }
}

#[test]
fn graph_digest_matches_the_python_reference_checker() {
    // Values printed by `python3 scripts/graph/check_graph.py --digest` (E11-01).
    assert_eq!(
        kd_graph::graph_digest(&read("testdata/graph/lighting-sample.json")),
        "f3c2732c2e1735493b1cd5619151ea993f3f4e0591872d46e1b2400025b74fa5"
    );
    assert_eq!(
        kd_graph::graph_digest(&read("testdata/graph/schema-cases/valid-all-kinds.json")),
        "cdea4918b290681868159d86e096e3492d42730988b1ad8e44a8a13fe1af5871"
    );
}

#[test]
fn requirement_fingerprints_match_the_sample() {
    let doc = kd_graph::read_document(&read("testdata/graph/lighting-sample.json")).unwrap();
    let mut n = 0;
    for node in doc.nodes.iter().filter(|n| n.kind == NodeKind::Requirement) {
        let Some(kd_graph::AttrValue::Str(text)) = node.attributes.get("text") else {
            panic!("{}: no text", node.id);
        };
        assert_eq!(
            node.fingerprint.as_deref(),
            Some(kd_graph::requirement_fingerprint(text).as_str()),
            "{}",
            node.id
        );
        n += 1;
    }
    assert_eq!(n, 29);
}

#[test]
fn every_negative_case_reports_its_expected_code() {
    for dir in ["testdata/graph/schema-cases", "testdata/graph/core-cases"] {
        let cases = obj(&expected(dir), "invalid");
        assert!(!cases.is_empty(), "{dir}");
        for (name, code) in cases {
            let got = codes(&read(&format!("{dir}/{name}")));
            assert!(
                got.contains(code.as_str()),
                "{dir}/{name}: want {code}, got {got:?}"
            );
            // Only invalid-self-loop-refines also reports the refines cycle that
            // the self-loop forms (the Python checker reports both as well).
            if name != "invalid-self-loop-refines.json" {
                assert_eq!(got.len(), 1, "{dir}/{name}: {got:?}");
            }
        }
    }
}

#[test]
fn duplicate_id_dangling_reference_and_invalid_edge_are_distinct_errors() {
    // E11-03 acceptance criterion 2: each negative gives exactly its own code,
    // and the three codes differ.
    let dir = "testdata/graph/schema-cases";
    let cases = [
        ("invalid-duplicate-node-id.json", ErrorCode::DupNode),
        ("invalid-dangling-edge.json", ErrorCode::Dangling),
        ("invalid-edge-kind.json", ErrorCode::InvalidEdge),
        ("invalid-edge-endpoint.json", ErrorCode::InvalidEdge),
        ("invalid-implements-inferred.json", ErrorCode::InvalidEdge),
    ];
    for (name, code) in cases {
        let errs = kd_graph::check_bytes(&read(&format!("{dir}/{name}"))).unwrap_err();
        assert!(!errs.is_empty());
        assert!(errs.iter().all(|d| d.code == code), "{name}: {errs:?}");
    }
    let distinct: BTreeSet<_> = [
        ErrorCode::DupNode,
        ErrorCode::Dangling,
        ErrorCode::InvalidEdge,
    ]
    .iter()
    .map(|c| c.as_str())
    .collect();
    assert_eq!(distinct.len(), 3);
}

#[test]
fn negative_cases_cover_every_error_code() {
    let mut seen = BTreeSet::new();
    for dir in ["testdata/graph/schema-cases", "testdata/graph/core-cases"] {
        for (_, code) in obj(&expected(dir), "invalid") {
            seen.insert(code);
        }
    }
    let all = [
        "E-PARSE",
        "E-SCHEMA",
        "E-INVALID-EDGE",
        "E-DUP-NODE",
        "E-DUP-EDGE",
        "E-DANGLING",
        "E-CONFIG",
        "E-EXTRACTOR",
        "E-SELF-LOOP",
        "E-STRUCTURE",
        "E-GAP",
        "E-SUPERSEDES",
        "E-ORDER",
        "E-NONCANONICAL",
        "E-NFC",
    ];
    for c in all {
        assert!(seen.contains(c), "no negative fixture for {c}");
    }
}

#[test]
fn every_fixture_file_is_listed() {
    let dir = "testdata/graph/core-cases";
    let exp = expected(dir);
    let mut listed: BTreeSet<String> = obj(&exp, "invalid").into_iter().map(|(k, _)| k).collect();
    listed.extend(obj(&exp, "normalize").into_iter().map(|(k, _)| k));
    listed.extend(list(&exp, "valid"));
    let present: BTreeSet<String> = std::fs::read_dir(repo().join(dir))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".json") && n != "expected-results.json")
        .collect();
    assert_eq!(listed, present);
}

#[test]
fn normalize_cases_produce_the_canonical_file() {
    let dir = "testdata/graph/core-cases";
    let cases = obj(&expected(dir), "normalize");
    assert!(!cases.is_empty());
    for (input, want) in cases {
        let raw = read(&format!("{dir}/{input}"));
        // The input itself is not canonical ...
        let got = codes(&raw);
        assert!(
            got.contains("E-ORDER") && got.contains("E-NONCANONICAL"),
            "{got:?}"
        );
        // ... and normalizing it gives exactly the expected canonical bytes.
        let out = kd_graph::normalize_bytes(&raw).unwrap();
        assert!(out == read(&format!("{dir}/{want}")), "{input}");
    }
}

#[test]
fn normalize_refuses_invalid_graphs() {
    let raw = read("testdata/graph/schema-cases/invalid-duplicate-node-id.json");
    let errs = kd_graph::normalize_bytes(&raw).unwrap_err();
    assert!(errs.iter().any(|d| d.code == ErrorCode::DupNode));
    let raw = read("testdata/graph/schema-cases/invalid-duplicate-json-key.json");
    let errs = kd_graph::normalize_bytes(&raw).unwrap_err();
    assert!(errs.iter().all(|d| d.code == ErrorCode::Parse));
}
