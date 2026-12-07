//! Fixed fixtures of the impact engine (testdata/impact/engine-cases/).
//!
//! - Every case gives exactly the stored expected output (bytes), twice in a row.
//! - Every case satisfies the hand-written expectations (expectations.json):
//!   classification counts and per-node classifications taken from
//!   docs/architecture/impact-propagation.md §11 or derived by hand from its
//!   rules, main-path rule sequences, conditions F1–F5, ABI/contract/artifact
//!   lists. These do not come from the engine's output.
//! - Every impacted node has one main path that starts at its seed, follows
//!   connected edges and ends at the node.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use common::*;
use kd_graph::json::Value;

fn run(c: &Case) -> (Vec<u8>, Value) {
    let a = kd_impact::analyze(&read(&c.base), &read(&c.head), &commits(c));
    let bytes = a.to_bytes();
    (bytes, a.document)
}

#[test]
fn outputs_match_expected_bytes_and_repeat_identically() {
    let cases = cases();
    assert!(cases.len() >= 37);
    let mut failed = Vec::new();
    for c in &cases {
        let (first, _) = run(c);
        let (second, _) = run(c);
        assert_eq!(first, second, "{}: two runs differ", c.name);
        if first != read(&c.expected) {
            failed.push(c.name.clone());
        }
    }
    assert!(
        failed.is_empty(),
        "differs from expected output: {failed:?}"
    );
}

fn strings(v: &Value) -> Vec<String> {
    arr(v).iter().map(|x| str_of(x).to_string()).collect()
}

fn ids(list: &Value) -> Vec<String> {
    arr(list)
        .iter()
        .map(|x| str_of(get(x, "id")).to_string())
        .collect()
}

#[test]
fn outputs_satisfy_hand_written_expectations() {
    let exp = parse(&read("testdata/impact/engine-cases/expectations.json"));
    let cases: BTreeMap<String, Case> = cases().into_iter().map(|c| (c.name.clone(), c)).collect();
    let mut checked = 0;
    for (name, e) in obj(get(&exp, "cases")) {
        let c = cases
            .get(name)
            .unwrap_or_else(|| panic!("{name}: not in cases.json"));
        let (_, doc) = run(c);
        let ctx = |what: &str| format!("{name}: {what}");
        assert_eq!(
            str_of(get(&doc, "status")),
            str_of(get(e, "status")),
            "{}",
            ctx("status")
        );
        let conds: Vec<String> = arr(get(get(&doc, "full_revalidation"), "conditions"))
            .iter()
            .map(|x| str_of(get(x, "condition")).to_string())
            .collect();
        assert_eq!(
            conds,
            strings(get(e, "conditions")),
            "{}",
            ctx("conditions")
        );
        checked += 1;
        if str_of(get(e, "status")) == "input_error" {
            assert_eq!(
                get(&doc, "impact"),
                &Value::Null,
                "{}",
                ctx("impact must be null")
            );
            continue;
        }
        let im = get(&doc, "impact");
        let summary = get(im, "summary");
        for (k, v) in obj(get(e, "summary")) {
            assert_eq!(
                int(get(summary, k)),
                int(v),
                "{}",
                ctx(&format!("summary.{k}"))
            );
        }
        let nodes: BTreeMap<&str, &Value> = arr(get(im, "nodes"))
            .iter()
            .map(|n| (str_of(get(n, "id")), n))
            .collect();
        if let Some(want) = opt(e, "nodes") {
            for (id, cls) in obj(want) {
                let n = nodes
                    .get(id.as_str())
                    .unwrap_or_else(|| panic!("{}", ctx(&format!("{id} not impacted"))));
                assert_eq!(str_of(get(n, "classification")), str_of(cls), "{}", ctx(id));
            }
            if opt(e, "complete") == Some(&Value::Bool(true)) {
                let want: BTreeSet<&str> = obj(want).keys().map(String::as_str).collect();
                let got: BTreeSet<&str> = nodes.keys().copied().collect();
                assert_eq!(got, want, "{}", ctx("complete node set"));
            }
        }
        if let Some(absent) = opt(e, "absent") {
            for id in strings(absent) {
                assert!(
                    !nodes.contains_key(id.as_str()),
                    "{}",
                    ctx(&format!("{id} must not be impacted"))
                );
            }
        }
        if let Some(kinds) = opt(e, "kinds") {
            for (cls, by_kind) in obj(kinds) {
                let mut got: BTreeMap<&str, i64> = BTreeMap::new();
                for n in nodes
                    .values()
                    .filter(|n| str_of(get(n, "classification")) == cls)
                {
                    *got.entry(str_of(get(n, "kind"))).or_default() += 1;
                }
                let want: BTreeMap<&str, i64> = obj(by_kind)
                    .iter()
                    .map(|(k, v)| (k.as_str(), int(v)))
                    .collect();
                assert_eq!(got, want, "{}", ctx(&format!("kinds of {cls}")));
            }
        }
        if let Some(nr) = opt(e, "not_reached") {
            let mut graph_ids: BTreeSet<String> = BTreeSet::new();
            for side in [&c.base, &c.head] {
                let g = kd_graph::read_document(&read(side)).unwrap();
                graph_ids.extend(g.nodes.into_iter().map(|n| n.id));
            }
            let outside: Vec<String> = graph_ids
                .into_iter()
                .filter(|i| !nodes.contains_key(i.as_str()))
                .collect();
            assert_eq!(outside, strings(nr), "{}", ctx("not reached"));
        }
        for (key, field) in [("paths", "rule"), ("path_graphs", "graph")] {
            if let Some(paths) = opt(e, key) {
                for (id, want) in obj(paths) {
                    let hops = arr(get(get(nodes[id.as_str()], "path"), "hops"));
                    let got: Vec<String> = hops
                        .iter()
                        .map(|h| str_of(get(h, field)).to_string())
                        .collect();
                    let want = strings(want);
                    let got = if key == "path_graphs" {
                        got[..want.len()].to_vec()
                    } else {
                        got
                    };
                    assert_eq!(got, want, "{}", ctx(&format!("{key} of {id}")));
                }
            }
        }
        for key in ["roles", "unknown_reasons"] {
            if let Some(m) = opt(e, key) {
                for (id, want) in obj(m) {
                    assert_eq!(
                        strings(get(nodes[id.as_str()], key)),
                        strings(want),
                        "{}",
                        ctx(&format!("{key} of {id}"))
                    );
                }
            }
        }
        for key in ["abi_impacts", "contract_impacts", "regeneration_candidates"] {
            let want = opt(e, key).map(strings).unwrap_or_default();
            assert_eq!(ids(get(im, key)), want, "{}", ctx(key));
        }
        let ffi: Vec<String> = arr(get(im, "ffi_edges"))
            .iter()
            .map(|x| str_of(get(x, "edge")).to_string())
            .collect();
        assert_eq!(
            ffi,
            opt(e, "ffi_edges").map(strings).unwrap_or_default(),
            "{}",
            ctx("ffi_edges")
        );
    }
    assert!(checked >= 20, "expectations checked: {checked}");
}

/// Acceptance criterion 4: every impacted node has at least one evidence path.
#[test]
fn every_impacted_node_has_a_connected_main_path() {
    let mut total = 0;
    for c in cases() {
        let (_, doc) = run(&c);
        let im = get(&doc, "impact");
        if im == &Value::Null {
            continue;
        }
        for n in arr(get(im, "nodes")) {
            total += 1;
            let id = str_of(get(n, "id"));
            let path = get(n, "path");
            let hops = arr(get(path, "hops"));
            assert_eq!(
                int(get(n, "depth")) as usize,
                hops.len(),
                "{}: {id}",
                c.name
            );
            let seed = get(path, "seed");
            let mut cur: String = match str_of(get(seed, "type")) {
                "node" => match get(seed, "head_id") {
                    Value::Null => str_of(get(seed, "base_id")).into(),
                    v => str_of(v).into(),
                },
                "edge" => {
                    assert_eq!(get(&hops[0], "edge"), get(seed, "edge"), "{}: {id}", c.name);
                    let (f, t) = ends(str_of(get(seed, "edge")));
                    if str_of(get(&hops[0], "direction")) == "reverse" {
                        t
                    } else {
                        f
                    }
                }
                _ => str_of(get(seed, "node")).into(),
            };
            for h in hops {
                let (f, t) = ends(str_of(get(h, "edge")));
                let (start, end) = if str_of(get(h, "direction")) == "reverse" {
                    (t, f)
                } else {
                    (f, t)
                };
                assert_eq!(start, cur, "{}: {id}: path is not connected", c.name);
                cur = end;
            }
            assert_eq!(cur, id, "{}: path does not end at the node", c.name);
        }
    }
    assert!(total > 500, "impacted nodes checked: {total}");
}

fn ends(edge: &str) -> (String, String) {
    let (f, rest) = edge.split_once(" -").unwrap();
    let (_, t) = rest.split_once("-> ").unwrap();
    (f.to_string(), t.to_string())
}

/// Output records both commits, configuration, schema and extractor versions (EVD-01).
#[test]
fn output_records_commits_configuration_and_versions() {
    for c in cases() {
        let (_, doc) = run(&c);
        for (side, commit) in [("base", &c.base_commit), ("head", &c.head_commit)] {
            let s = get(&doc, side);
            assert_eq!(str_of(get(s, "commit")), commit, "{}", c.name);
            assert_eq!(str_of(get(s, "graph_sha256")).len(), 64, "{}", c.name);
            if str_of(get(&doc, "status")) == "computed" {
                for k in ["schema", "schema_version", "configuration"] {
                    assert!(!str_of(get(s, k)).is_empty(), "{}: {side}.{k}", c.name);
                }
                assert!(!arr(get(s, "extractors")).is_empty(), "{}", c.name);
            }
        }
        let g = get(&doc, "generator");
        assert_eq!(str_of(get(g, "name")), "kd-impact");
        assert_eq!(
            str_of(get(get(g, "rules"), "propagation")),
            kd_impact::PROPAGATION_RULES_VERSION
        );
    }
}
