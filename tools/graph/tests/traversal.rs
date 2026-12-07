//! Reverse index and traversal on cyclic graphs (E11-03 acceptance criterion 4:
//! traversal stops on a graph with cycles).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use kd_graph::traverse::find_cycle;
use kd_graph::{
    Analysis, Direction, Document, Edge, EdgeKind, Evidence, Extractor, GraphIndex, Location, Node,
    NodeKind, Origin,
};

fn read_doc(rel: &str) -> Document {
    let raw = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(rel),
    )
    .unwrap();
    kd_graph::check_bytes(&raw).unwrap()
}

fn set<'a>(ids: &[&'a str]) -> BTreeSet<&'a str> {
    ids.iter().copied().collect()
}

const A: &str = "fn:kd_cycles::a";
const B: &str = "fn:kd_cycles::b";
const C: &str = "fn:kd_cycles::c";
const D: &str = "fn:kd_cycles::d";
const E: &str = "fn:kd_cycles::e";
const S: &str = "fn:kd_cycles::self_rec";

fn all(_: &Edge) -> bool {
    true
}

#[test]
fn reachability_stops_on_cycles_fixture() {
    // valid-cycles.json: a->b->c->a, c<->d, e->a, self_rec->self_rec, self_rec->e.
    let doc = read_doc("testdata/graph/core-cases/valid-cycles.json");
    let ix = GraphIndex::new(&doc);
    assert_eq!(
        ix.reachable(&[A], Direction::Forward, all),
        set(&[A, B, C, D])
    );
    assert_eq!(
        ix.reachable(&[S], Direction::Forward, all),
        set(&[S, E, A, B, C, D])
    );
    assert_eq!(
        ix.reachable(&[A], Direction::Reverse, all),
        set(&[A, B, C, D, E, S])
    );
    assert_eq!(ix.reachable(&[S], Direction::Reverse, all), set(&[S]));
    assert_eq!(
        ix.reachable(&["fn:nope"], Direction::Forward, all),
        BTreeSet::new()
    );

    let p = ix.shortest_path(S, D, Direction::Forward, all).unwrap();
    let hops: Vec<&str> = p.iter().map(|e| e.to.as_str()).collect();
    assert_eq!(hops, vec![E, A, B, C, D]);
    assert!(ix.shortest_path(A, S, Direction::Forward, all).is_none());
    let back = ix.shortest_path(D, S, Direction::Reverse, all).unwrap();
    assert_eq!(back.len(), 5);

    let paths = ix.simple_paths(A, D, Direction::Forward, all, usize::MAX);
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0].len(), 3);
    let paths = ix.simple_paths(S, C, Direction::Forward, all, usize::MAX);
    assert_eq!(paths.len(), 1); // self_rec -> e -> a -> b -> c
    assert_eq!(paths[0].len(), 4);

    let mut adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for e in &doc.edges {
        adj.entry(e.from.as_str()).or_default().push(e.to.as_str());
    }
    let cycle = find_cycle(&adj).expect("cycle");
    assert_eq!(cycle.first(), cycle.last());
}

#[test]
fn traversals_stop_from_every_node_of_the_all_kinds_fixture() {
    // Self-loop (depth), mutual recursion (is_even/is_odd), type/field cycle (Tree).
    let doc = read_doc("testdata/graph/schema-cases/valid-all-kinds.json");
    let ix = GraphIndex::new(&doc);
    for n in &doc.nodes {
        for dir in [Direction::Forward, Direction::Reverse] {
            let r = ix.reachable(&[n.id.as_str()], dir, all);
            assert!(r.contains(n.id.as_str()));
            assert!(r.len() <= doc.nodes.len());
            for m in &r {
                let _ = ix.simple_paths(&n.id, m, dir, all, 1000);
            }
        }
    }
    // The Tree type is reached back from its own field through the cycle.
    let r = ix.reachable(&["type:kd_example::Tree"], Direction::Reverse, all);
    assert!(r.contains("field:kd_example::Tree::Node::children"));
    assert!(r.contains("fn:kd_example::depth"));
    let r = ix.reachable(&["fn:kd_example::is_even"], Direction::Forward, |e| {
        e.kind == EdgeKind::DependsOn
    });
    assert_eq!(r, set(&["fn:kd_example::is_even", "fn:kd_example::is_odd"]));
}

#[test]
fn reverse_index_matches_a_linear_scan() {
    let doc = read_doc("testdata/graph/lighting-sample.json");
    let ix = GraphIndex::new(&doc);
    for n in &doc.nodes {
        let want_in: Vec<&Edge> = doc.edges.iter().filter(|e| e.to == n.id).collect();
        let want_out: Vec<&Edge> = doc.edges.iter().filter(|e| e.from == n.id).collect();
        assert_eq!(ix.incoming(&n.id), want_in.as_slice(), "{}", n.id);
        assert_eq!(ix.outgoing(&n.id), want_out.as_slice(), "{}", n.id);
        assert_eq!(ix.node(&n.id), Some(n));
    }
    // A requirement reaches back to the transitions and tests that point at it.
    let r = ix.reachable(&["req:LGT-003.2"], Direction::Reverse, all);
    assert!(r.contains("tr:lighting/T-068"));
}

// ---- synthetic graphs -------------------------------------------------------

fn fn_node(id: &str) -> Node {
    Node {
        id: id.to_string(),
        kind: NodeKind::Function,
        name: id.to_string(),
        origin: Origin::Extracted,
        analysis: Analysis::Resolved,
        fingerprint: None,
        location: None,
        attributes: BTreeMap::new(),
        supersedes: Vec::new(),
    }
}

fn dep(from: &str, to: &str) -> Edge {
    Edge {
        kind: EdgeKind::DependsOn,
        from: from.to_string(),
        to: to.to_string(),
        origin: Origin::Extracted,
        analysis: Analysis::Resolved,
        config: "config:t".to_string(),
        evidence: vec![Evidence {
            extractor: "syn".into(),
            method: "syn".into(),
            source: Location::new("src/lib.rs"),
        }],
    }
}

fn synthetic(nodes: Vec<String>, edges: Vec<(String, String)>) -> Document {
    let mut d = Document::new("config:t");
    d.extractors.push(Extractor {
        id: "syn".into(),
        name: "syn".into(),
        version: "0.1.0".into(),
    });
    let mut cfg = fn_node("config:t");
    cfg.kind = NodeKind::Config;
    cfg.origin = Origin::Declared;
    for (k, v) in [
        ("target", kd_graph::AttrValue::Str("x".into())),
        ("features", kd_graph::AttrValue::StrList(vec![])),
        ("cfg", kd_graph::AttrValue::StrList(vec![])),
    ] {
        cfg.attributes.insert(k.into(), v);
    }
    d.nodes.push(cfg);
    d.nodes.extend(nodes.iter().map(|n| fn_node(n)));
    d.edges.extend(edges.iter().map(|(f, t)| dep(f, t)));
    d.normalize();
    d
}

#[test]
fn long_ring_does_not_overflow_the_stack() {
    let n = 100_000;
    let ids: Vec<String> = (0..n).map(|i| format!("fn:ring::f{i}")).collect();
    let edges = (0..n)
        .map(|i| (ids[i].clone(), ids[(i + 1) % n].clone()))
        .collect();
    let doc = synthetic(ids.clone(), edges);
    assert!(kd_graph::check_document(&doc).is_ok());
    let ix = GraphIndex::new(&doc);
    assert_eq!(
        ix.reachable(&[ids[0].as_str()], Direction::Forward, all)
            .len(),
        n
    );
    assert_eq!(
        ix.reachable(&[ids[0].as_str()], Direction::Reverse, all)
            .len(),
        n
    );
    let p = ix.simple_paths(&ids[0], &ids[n - 1], Direction::Forward, all, 10);
    assert_eq!(p.len(), 1);
    assert_eq!(p[0].len(), n - 1);
    let p = ix
        .shortest_path(&ids[1], &ids[0], Direction::Forward, all)
        .unwrap();
    assert_eq!(p.len(), n - 1);
}

#[test]
fn simple_paths_in_a_complete_graph_are_finite_and_bounded() {
    let make = |n: usize| {
        let ids: Vec<String> = (0..n).map(|i| format!("fn:k::f{i}")).collect();
        let mut edges = Vec::new();
        for a in &ids {
            for b in &ids {
                edges.push((a.clone(), b.clone())); // includes self-loops
            }
        }
        (synthetic(ids.clone(), edges), ids)
    };
    // K6 with self-loops: simple paths from x to y = sum_{k=0..4} 4!/(4-k)! = 65.
    let (doc, ids) = make(6);
    let ix = GraphIndex::new(&doc);
    let paths = ix.simple_paths(&ids[0], &ids[5], Direction::Forward, all, usize::MAX);
    assert_eq!(paths.len(), 65);
    let distinct: BTreeSet<Vec<&str>> = paths
        .iter()
        .map(|p| p.iter().map(|e| e.to.as_str()).collect())
        .collect();
    assert_eq!(distinct.len(), 65);
    for p in &paths {
        let mut seen = BTreeSet::from([ids[0].as_str()]);
        for e in p {
            assert!(seen.insert(e.to.as_str()), "node repeated on a path");
        }
    }
    // K10 has ~110k simple paths between two nodes; the limit bounds the work.
    let (doc, ids) = make(10);
    let ix = GraphIndex::new(&doc);
    assert_eq!(
        ix.simple_paths(&ids[0], &ids[9], Direction::Reverse, all, 1000)
            .len(),
        1000
    );
    assert_eq!(
        ix.reachable(&[ids[3].as_str()], Direction::Forward, all)
            .len(),
        10
    );
}
