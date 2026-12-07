//! Properties required by docs/architecture/impact-propagation.md:
//!
//! - §6.4 (non-shrinkage): replacing a resolved edge by an `unknown` one, making
//!   a node unanalyzed, or putting a node inside an analysis gap never removes a
//!   node from the impact set. Checked on every small fixture case by mutating
//!   each edge and each node in turn.
//! - §8 / IMP-01 (determinism): the output does not depend on the order in
//!   which the input graphs list their elements.
//! - §6.5 F1: an input error is never reported as an empty impact.

mod common;

use std::collections::BTreeSet;

use common::*;
use kd_graph::json::Value;
use kd_graph::{Analysis, Document, Gap, UnknownReason};

fn impact_set(base: &[u8], head: &[u8]) -> Option<BTreeSet<String>> {
    let a = kd_impact::analyze(base, head, &placeholder_commits());
    if !a.computed {
        return None;
    }
    Some(
        arr(get(get(&a.document, "impact"), "nodes"))
            .iter()
            .map(|n| str_of(get(n, "id")).to_string())
            .collect(),
    )
}

/// Entries of the semantic diff as `(class, base, head)` strings. §6.4 compares
/// runs with the same diff: a mutation that removes a diff entry (e.g. making
/// both sides of an edge whose analysis changed `unknown`, so that the change
/// disappears) is not an instance of the property and is skipped.
fn diff_entries(base: &[u8], head: &[u8]) -> BTreeSet<String> {
    let d = kd_impact::diff::semantic_diff(base, head).expect("comparable");
    let mut out: BTreeSet<String> = d
        .nodes
        .iter()
        .map(|e| format!("node {} {:?} {:?}", e.class.as_str(), e.base_id, e.head_id))
        .collect();
    out.extend(
        d.edges
            .iter()
            .map(|e| format!("edge {} {:?}", e.class.as_str(), e.key)),
    );
    out
}

/// Canonical bytes of the mutated document if it is still a valid graph.
fn bytes(doc: &Document) -> Option<Vec<u8>> {
    let raw = doc.to_canonical_bytes();
    kd_graph::check_bytes(&raw).ok().map(|_| raw)
}

type Small = (
    String,
    Document,
    Document,
    BTreeSet<String>,
    BTreeSet<String>,
);

fn small_cases() -> Vec<Small> {
    let mut out = Vec::new();
    for c in cases() {
        let (b, h) = (read(&c.base), read(&c.head));
        let Some(set) = impact_set(&b, &h) else {
            continue;
        };
        let (Ok(bd), Ok(hd)) = (kd_graph::read_document(&b), kd_graph::read_document(&h)) else {
            continue;
        };
        if bd.nodes.len() > 20 {
            continue; // the lighting cases are covered by the fixture tests only (run time)
        }
        out.push((c.name, bd, hd, set, diff_entries(&b, &h)));
    }
    out
}

#[test]
fn unknown_edge_never_shrinks_the_impact_set() {
    let mut tested = 0;
    for (name, bd, hd, orig, entries) in small_cases() {
        let keys: BTreeSet<(String, String, String)> = bd
            .edges
            .iter()
            .chain(hd.edges.iter())
            .filter(|e| e.analysis == Analysis::Resolved)
            .map(|e| (e.from.clone(), e.kind.as_str().to_string(), e.to.clone()))
            .collect();
        for key in keys {
            let mutate = |d: &Document| {
                let mut d = d.clone();
                for e in &mut d.edges {
                    if (e.from.as_str(), e.kind.as_str(), e.to.as_str())
                        == (key.0.as_str(), key.1.as_str(), key.2.as_str())
                    {
                        e.analysis = Analysis::Unknown(UnknownReason::PathUnresolved);
                    }
                }
                d
            };
            let (Some(b), Some(h)) = (bytes(&mutate(&bd)), bytes(&mutate(&hd))) else {
                continue;
            };
            if !diff_entries(&b, &h).is_superset(&entries) {
                continue;
            }
            let got = impact_set(&b, &h).expect("still comparable");
            assert!(
                got.is_superset(&orig),
                "{name}: edge {key:?} made unknown removed {:?}",
                orig.difference(&got).collect::<Vec<_>>()
            );
            tested += 1;
        }
    }
    eprintln!("edge mutations tested: {tested}");
    assert!(tested > 200, "edge mutations tested: {tested}");
}

#[test]
fn unanalyzed_node_never_shrinks_the_impact_set() {
    let mut tested = 0;
    for (name, bd, hd, orig, entries) in small_cases() {
        let ids: BTreeSet<String> = bd
            .nodes
            .iter()
            .chain(hd.nodes.iter())
            .map(|n| n.id.clone())
            .collect();
        for id in ids {
            let mutate = |d: &Document| {
                let mut d = d.clone();
                if !d.nodes.iter().any(|n| n.id == id) {
                    return d;
                }
                for n in &mut d.nodes {
                    if n.id == id {
                        n.analysis = Analysis::Unknown(UnknownReason::NotAnalyzed);
                    }
                }
                // graph-v0 requires an unknown node to be covered by a gap (E-GAP).
                d.analysis_gaps.push(Gap {
                    scope: id.clone(),
                    reason: UnknownReason::NotAnalyzed,
                    config: d.configuration.clone(),
                    detail: "property test".into(),
                });
                d
            };
            let (Some(b), Some(h)) = (bytes(&mutate(&bd)), bytes(&mutate(&hd))) else {
                continue;
            };
            if !diff_entries(&b, &h).is_superset(&entries) {
                continue;
            }
            let got = impact_set(&b, &h).expect("still comparable");
            assert!(
                got.is_superset(&orig),
                "{name}: node {id} made unanalyzed removed {:?}",
                orig.difference(&got).collect::<Vec<_>>()
            );
            tested += 1;
        }
    }
    eprintln!("node mutations tested: {tested}");
    assert!(tested > 200, "node mutations tested: {tested}");
}

#[test]
fn analysis_gap_never_shrinks_the_impact_set() {
    let mut tested = 0;
    for (name, bd, hd, orig, entries) in small_cases() {
        let ids: BTreeSet<String> = bd
            .nodes
            .iter()
            .filter(|n| hd.nodes.iter().any(|m| m.id == n.id))
            .map(|n| n.id.clone())
            .collect();
        for id in ids {
            let mutate = |d: &Document| {
                let mut d = d.clone();
                d.analysis_gaps.push(Gap {
                    scope: id.clone(),
                    reason: UnknownReason::NotAnalyzed,
                    config: d.configuration.clone(),
                    detail: "property test".into(),
                });
                d
            };
            let (Some(b), Some(h)) = (bytes(&mutate(&bd)), bytes(&mutate(&hd))) else {
                continue;
            };
            if !diff_entries(&b, &h).is_superset(&entries) {
                continue;
            }
            let got = impact_set(&b, &h).expect("still comparable");
            assert!(
                got.is_superset(&orig),
                "{name}: gap on {id} removed {:?}",
                orig.difference(&got).collect::<Vec<_>>()
            );
            tested += 1;
        }
    }
    eprintln!("gap mutations tested: {tested}");
    assert!(tested > 100, "gap mutations tested: {tested}");
}

/// The input graphs must be canonical (graph-v0 P1), so element order cannot
/// vary in valid input; what can vary is the order in which a producer built
/// the document. Building the same graphs in reverse order and normalizing
/// must give the same output bytes.
#[test]
fn output_does_not_depend_on_production_order() {
    for c in cases() {
        let (b, h) = (read(&c.base), read(&c.head));
        let (Ok(mut bd), Ok(mut hd)) = (kd_graph::read_document(&b), kd_graph::read_document(&h))
        else {
            continue;
        };
        if kd_graph::check_bytes(&b).is_err() || kd_graph::check_bytes(&h).is_err() {
            continue;
        }
        for d in [&mut bd, &mut hd] {
            d.nodes.reverse();
            d.edges.reverse();
            d.analysis_gaps.reverse();
        }
        let a1 = kd_impact::analyze(&b, &h, &commits(&c)).to_bytes();
        let a2 = kd_impact::analyze(
            &bd.to_canonical_bytes(),
            &hd.to_canonical_bytes(),
            &commits(&c),
        )
        .to_bytes();
        assert_eq!(a1, a2, "{}", c.name);
    }
}

#[test]
fn input_error_is_never_an_empty_impact() {
    let base = read("testdata/impact/diff-cases/c01-identical/base.json");
    for bad in [&b"{"[..], b"", b"{\"schema\": \"katadrive.graph\"}"] {
        let a = kd_impact::analyze(&base, bad, &placeholder_commits());
        assert!(!a.computed);
        assert_eq!(str_of(get(&a.document, "status")), "input_error");
        assert_eq!(get(&a.document, "impact"), &Value::Null);
        let fr = get(&a.document, "full_revalidation");
        assert_eq!(get(fr, "recommended"), &Value::Bool(true));
        assert_eq!(
            str_of(get(&arr(get(fr, "conditions"))[0], "condition")),
            "F1"
        );
        // The unreadable side still records its commit and input hash.
        let head = get(&a.document, "head");
        assert_eq!(str_of(get(head, "commit")), "2".repeat(40));
        assert_eq!(get(head, "schema"), &Value::Null);
    }
}

#[test]
fn commit_format() {
    assert!(kd_impact::commit_ok(&"a".repeat(40)));
    assert!(kd_impact::commit_ok(&"0".repeat(64)));
    for bad in [
        "",
        "HEAD",
        "abc",
        &"A".repeat(40),
        &"g".repeat(40),
        &"a".repeat(41),
    ] {
        assert!(!kd_impact::commit_ok(bad), "{bad}");
    }
}
