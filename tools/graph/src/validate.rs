//! Integrity checks that JSON Schema cannot express (`docs/architecture/graph.md` §9).

use std::collections::{BTreeMap, BTreeSet};

use crate::diag::{Diagnostic, ErrorCode};
use crate::ids;
use crate::json::Value;
use crate::model::{Analysis, AttrValue, Document, EdgeKind, Evidence, NodeKind};
use crate::traverse::find_cycle;

/// Report every string (keys included) of a parsed document that is not in
/// Unicode NFC (`E-NFC`).
pub fn nfc_errors(v: &Value) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    walk_strings(v, &mut String::new(), &mut out);
    out
}

fn check_nfc(s: &str, path: &str, out: &mut Vec<Diagnostic>) {
    if !unicode_normalization::is_nfc(s) {
        out.push(Diagnostic::new(
            ErrorCode::Nfc,
            path,
            "string is not in Unicode NFC",
        ));
    }
}

fn walk_strings(v: &Value, path: &mut String, out: &mut Vec<Diagnostic>) {
    match v {
        Value::Str(s) => check_nfc(s, path, out),
        Value::Array(items) => {
            for (i, x) in items.iter().enumerate() {
                let len = path.len();
                path.push_str(&format!("/{i}"));
                walk_strings(x, path, out);
                path.truncate(len);
            }
        }
        Value::Object(m) => {
            for (k, x) in m {
                let len = path.len();
                path.push('/');
                path.push_str(k);
                check_nfc(k, path, out);
                walk_strings(x, path, out);
                path.truncate(len);
            }
        }
        _ => {}
    }
}

/// Integrity checks on a schema-valid document: duplicates, dangling
/// references, configuration, extractors, self-loops, structural cycles, gap
/// coverage, supersedes and canonical order. Byte-level checks (`E-NFC`,
/// `E-NONCANONICAL`) are done by [`crate::check_bytes`].
pub fn integrity_errors(doc: &Document) -> Vec<Diagnostic> {
    let mut errs = Vec::new();
    let mut err = |code: ErrorCode, path: String, msg: String| {
        errs.push(Diagnostic::new(code, path, msg));
    };
    let config = doc.configuration.as_str();

    // E-EXTRACTOR (declarations)
    let mut extractor_ids = BTreeSet::new();
    for (i, e) in doc.extractors.iter().enumerate() {
        if !extractor_ids.insert(e.id.as_str()) {
            err(
                ErrorCode::Extractor,
                format!("/extractors/{i}"),
                format!("duplicate extractor ID '{}'", e.id),
            );
        }
    }
    let check_evidence = |evs: &[&Evidence], where_: &str, errs: &mut Vec<Diagnostic>| {
        for (j, ev) in evs.iter().enumerate() {
            if !extractor_ids.contains(ev.extractor.as_str()) {
                errs.push(Diagnostic::new(
                    ErrorCode::Extractor,
                    format!("{where_}/evidence/{j}"),
                    format!("undeclared extractor '{}'", ev.extractor),
                ));
            }
        }
    };

    // E-DUP-NODE
    let mut by_id: BTreeMap<&str, usize> = BTreeMap::new();
    for (i, n) in doc.nodes.iter().enumerate() {
        if by_id.contains_key(n.id.as_str()) {
            err(
                ErrorCode::DupNode,
                format!("/nodes/{i}"),
                format!("duplicate node ID '{}'", n.id),
            );
        } else {
            by_id.insert(&n.id, i);
        }
    }
    if !by_id.contains_key(config) {
        err(
            ErrorCode::Dangling,
            "/configuration".into(),
            format!("'{config}' is not a node of this document"),
        );
    }

    // Edges
    let mut seen_edges = BTreeSet::new();
    let mut contains_parent: BTreeMap<&str, &str> = BTreeMap::new();
    let mut contains_adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut refines_adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut edge_errs = Vec::new();
    for (i, e) in doc.edges.iter().enumerate() {
        let where_ = format!("/edges/{i}");
        if !seen_edges.insert((e.kind, e.from.as_str(), e.to.as_str())) {
            edge_errs.push(Diagnostic::new(
                ErrorCode::DupEdge,
                where_.clone(),
                format!("duplicate edge {}", e.stable_id()),
            ));
        }
        for (end, id) in [("from", &e.from), ("to", &e.to)] {
            if !by_id.contains_key(id.as_str()) {
                edge_errs.push(Diagnostic::new(
                    ErrorCode::Dangling,
                    format!("{where_}/{end}"),
                    format!("'{id}' is not a node of this document"),
                ));
            }
        }
        if e.config != config {
            edge_errs.push(Diagnostic::new(
                ErrorCode::Config,
                format!("{where_}/config"),
                format!(
                    "'{}' differs from the document configuration '{config}'",
                    e.config
                ),
            ));
        }
        if e.from == e.to && e.kind != EdgeKind::DependsOn {
            edge_errs.push(Diagnostic::new(
                ErrorCode::SelfLoop,
                where_.clone(),
                format!("self-loop of {} on '{}'", e.kind.as_str(), e.from),
            ));
        }
        let evs: Vec<&Evidence> = e.evidence.iter().collect();
        check_evidence(&evs, &where_, &mut edge_errs);
        match e.kind {
            EdgeKind::Contains => {
                if let Some(prev) = contains_parent.get(e.to.as_str()) {
                    if *prev != e.from {
                        edge_errs.push(Diagnostic::new(
                            ErrorCode::Structure,
                            where_.clone(),
                            format!(
                                "'{}' has two contains parents ('{prev}', '{}')",
                                e.to, e.from
                            ),
                        ));
                    }
                } else {
                    contains_parent.insert(&e.to, &e.from);
                }
                contains_adj.entry(&e.from).or_default().push(&e.to);
            }
            EdgeKind::Refines => refines_adj.entry(&e.from).or_default().push(&e.to),
            _ => {}
        }
    }
    errs.append(&mut edge_errs);
    for (name, adj) in [("contains", &contains_adj), ("refines", &refines_adj)] {
        if let Some(cycle) = find_cycle(adj) {
            errs.push(Diagnostic::new(
                ErrorCode::Structure,
                "",
                format!("{name} has a cycle: {}", cycle.join(" -> ")),
            ));
        }
    }

    // Gaps
    let mut gap_scopes = BTreeSet::new();
    for (i, g) in doc.analysis_gaps.iter().enumerate() {
        if !by_id.contains_key(g.scope.as_str()) {
            errs.push(Diagnostic::new(
                ErrorCode::Dangling,
                format!("/analysis_gaps/{i}/scope"),
                format!("'{}' is not a node of this document", g.scope),
            ));
        }
        if g.config != config {
            errs.push(Diagnostic::new(
                ErrorCode::Config,
                format!("/analysis_gaps/{i}/config"),
                format!(
                    "'{}' differs from the document configuration '{config}'",
                    g.config
                ),
            ));
        }
        gap_scopes.insert(g.scope.as_str());
    }

    // E-GAP: unknown nodes must be covered by a gap on themselves or on a contains-ancestor.
    for (i, n) in doc.nodes.iter().enumerate() {
        if n.analysis == Analysis::Resolved {
            continue;
        }
        let mut cur = Some(n.id.as_str());
        let mut visited = BTreeSet::new();
        let mut covered = false;
        while let Some(c) = cur {
            if !visited.insert(c) {
                break;
            }
            if gap_scopes.contains(c) {
                covered = true;
                break;
            }
            cur = contains_parent.get(c).copied();
        }
        if !covered {
            errs.push(Diagnostic::new(
                ErrorCode::Gap,
                format!("/nodes/{i}"),
                format!(
                    "node '{}' has analysis=unknown but is not covered by analysis_gaps",
                    n.id
                ),
            ));
        }
    }

    // E-SUPERSEDES
    let mut superseded_by: BTreeMap<&str, &str> = BTreeMap::new();
    for (i, n) in doc.nodes.iter().enumerate() {
        for (j, s) in n.supersedes.iter().enumerate() {
            let where_ = format!("/nodes/{i}/supersedes/{j}");
            let prev = s.previous_id.as_str();
            if by_id.contains_key(prev) {
                errs.push(Diagnostic::new(
                    ErrorCode::Supersedes,
                    where_.clone(),
                    format!("previous ID '{prev}' is still a node of this document"),
                ));
            }
            if ids::prefix_of(prev) != ids::prefix_of(&n.id) {
                errs.push(Diagnostic::new(
                    ErrorCode::Supersedes,
                    where_.clone(),
                    format!("previous ID '{prev}' and '{}' have different kinds", n.id),
                ));
            }
            if let Some(other) = superseded_by.get(prev) {
                errs.push(Diagnostic::new(
                    ErrorCode::Supersedes,
                    where_.clone(),
                    format!("previous ID '{prev}' is also superseded by '{other}'"),
                ));
            } else {
                superseded_by.insert(prev, &n.id);
            }
            // `where_` points at the supersedes entry; its evidence is a single object.
            let before = errs.len();
            check_evidence(&[&s.evidence], &where_, &mut errs);
            for d in &mut errs[before..] {
                d.path = format!("{where_}/evidence");
            }
        }
    }

    // E-ORDER
    order_errors(doc, &mut errs);
    errs
}

fn first_unsorted<T, K: Ord>(items: &[T], key: impl Fn(&T) -> K) -> Option<usize> {
    items.windows(2).position(|w| key(&w[0]) > key(&w[1]))
}

fn order_errors(doc: &Document, errs: &mut Vec<Diagnostic>) {
    let mut config_errs = Vec::new();
    let mut report = |pos: Option<usize>, where_: String| {
        if let Some(k) = pos {
            errs.push(Diagnostic::new(
                ErrorCode::Order,
                where_,
                format!("items {k} and {} are not in canonical order", k + 1),
            ));
        }
    };
    report(
        first_unsorted(&doc.extractors, |x| x.id.clone()),
        "/extractors".into(),
    );
    report(
        first_unsorted(&doc.nodes, |x| x.id.clone()),
        "/nodes".into(),
    );
    report(
        first_unsorted(&doc.edges, |e| {
            let (f, k, t) = e.sort_key();
            (f.to_string(), k.to_string(), t.to_string())
        }),
        "/edges".into(),
    );
    report(
        first_unsorted(&doc.analysis_gaps, |g| {
            (g.scope.clone(), g.reason.as_str().to_string())
        }),
        "/analysis_gaps".into(),
    );
    for (i, e) in doc.edges.iter().enumerate() {
        report(
            first_unsorted(&e.evidence, |ev| {
                let (a, b, c, d, n) = ev.sort_key();
                (
                    a.to_string(),
                    b.to_string(),
                    c.to_string(),
                    d.to_string(),
                    n,
                )
            }),
            format!("/edges/{i}/evidence"),
        );
    }
    for (i, n) in doc.nodes.iter().enumerate() {
        report(
            first_unsorted(&n.supersedes, |s| s.previous_id.clone()),
            format!("/nodes/{i}/supersedes"),
        );
        if n.kind == NodeKind::Config {
            for attr in ["features", "cfg"] {
                if let Some(AttrValue::StrList(vals)) = n.attributes.get(attr) {
                    let sorted_unique = vals.windows(2).all(|w| w[0] < w[1]);
                    if !sorted_unique {
                        config_errs.push(Diagnostic::new(
                            ErrorCode::Order,
                            format!("/nodes/{i}/attributes/{attr}"),
                            "must be sorted ascending without duplicates",
                        ));
                    }
                }
            }
        }
    }
    errs.append(&mut config_errs);
}
