//! `kd-impact`: change impact analysis (host tool, Issue E12-03, requirements
//! IMP-01 and EVD-01).
//!
//! Input: two graph-v0 documents (base, head) built with the same schema,
//! extractor versions and configuration, plus the source commits they were
//! built from. Output: one `impact-v0` document
//! (`docs/schemas/impact-v0.schema.json`) with
//!
//! - the semantic diff (`docs/architecture/semantic-diff.md`, E12-01),
//! - the impact set with `seed`/`direct`/`transitive`/`unknown` and one main
//!   evidence path per node (`docs/architecture/impact-propagation.md`, E12-02),
//! - related requirements, tests and proofs, ABI and contract impacts,
//!   regeneration candidates, unanalyzed parts, and the full-revalidation
//!   conditions F1–F5,
//! - both commits, configurations, graph schema versions, extractor versions,
//!   input hashes and the version of this tool.
//!
//! The output is a pure function of the inputs: no clock, no environment, no
//! paths, ordered collections only. The same input gives the same bytes.
//! Rebuilding graphs from git (E14-03) and the revalidation plan (E12-04) are
//! out of scope.

#![forbid(unsafe_code)]

pub mod diff;
pub mod propagate;
mod val;

use std::collections::{BTreeMap, BTreeSet};

use kd_graph::json::Value;
use kd_graph::{Document, NodeKind};

use diff::{DiffError, SemanticDiff};
use propagate::{Class, Entrance, Propagation};
use val::{int, obj, opt_s, s, strs};

/// Value of `schema` of an impact document.
pub const SCHEMA_ID: &str = "katadrive.impact";
/// The impact-v0 version this crate writes.
pub const SCHEMA_VERSION: &str = "0.1.0";
/// Version of the propagation rules implemented (impact-propagation.md).
pub const PROPAGATION_RULES_VERSION: &str = "0.1.1";
/// Name of this tool in the output.
pub const TOOL_NAME: &str = "kd-impact";

/// Source commits of the two graphs (EVD-01). Hexadecimal Git object names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Commits {
    pub base: String,
    pub head: String,
}

/// A commit is 40 (SHA-1) or 64 (SHA-256) lowercase hexadecimal digits.
pub fn commit_ok(c: &str) -> bool {
    (c.len() == 40 || c.len() == 64)
        && c.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Result of [`analyze`].
#[derive(Debug, Clone)]
pub struct Analysis {
    pub document: Value,
    /// False when the diff could not be computed (input error, F1).
    pub computed: bool,
}

impl Analysis {
    /// Canonical bytes (keys sorted, indent 2, trailing LF; graph.md §8).
    pub fn to_bytes(&self) -> Vec<u8> {
        kd_graph::json::to_canonical_bytes(&self.document)
    }
}

/// Analyze the impact of the change from `base_raw` to `head_raw`.
pub fn analyze(base_raw: &[u8], head_raw: &[u8], commits: &Commits) -> Analysis {
    match diff::semantic_diff(base_raw, head_raw) {
        Ok(d) => {
            let p = propagate::propagate(&d);
            Analysis {
                document: computed_doc(&d, &p, base_raw, head_raw, commits),
                computed: true,
            }
        }
        Err(e) => Analysis {
            document: error_doc(&e, base_raw, head_raw, commits),
            computed: false,
        },
    }
}

fn tool_value() -> Value {
    obj([
        ("name", s(TOOL_NAME)),
        ("version", s(env!("CARGO_PKG_VERSION"))),
        (
            "rules",
            obj([
                ("propagation", s(PROPAGATION_RULES_VERSION)),
                ("semantic_diff", s(diff::FORMAT_VERSION)),
            ]),
        ),
    ])
}

/// One side of the comparison. `doc` is `None` when the graph cannot be read.
fn side_value(doc: Option<&Document>, raw: &[u8], commit: &str) -> Value {
    let mut m: BTreeMap<String, Value> = BTreeMap::new();
    m.insert("commit".into(), s(commit));
    // SHA-256 of the input bytes. For a valid (canonical) graph this is the
    // graph content hash of graph.md §8.
    m.insert("graph_sha256".into(), s(&kd_graph::graph_digest(raw)));
    match doc {
        None => {
            for k in [
                "configuration",
                "configuration_attributes",
                "extractors",
                "schema",
                "schema_version",
            ] {
                m.insert(k.into(), Value::Null);
            }
        }
        Some(d) => {
            m.insert("schema".into(), s(kd_graph::SCHEMA_ID));
            m.insert("schema_version".into(), s(&d.schema_version));
            m.insert("configuration".into(), s(&d.configuration));
            let cfg = d
                .nodes
                .iter()
                .find(|n| n.id == d.configuration && n.kind == NodeKind::Config);
            m.insert(
                "configuration_attributes".into(),
                cfg.map_or(Value::Null, |n| val::attrs(&n.attributes)),
            );
            let mut ext: Vec<_> = d.extractors.iter().collect();
            ext.sort();
            m.insert(
                "extractors".into(),
                Value::Array(
                    ext.into_iter()
                        .map(|e| {
                            obj([
                                ("id", s(&e.id)),
                                ("name", s(&e.name)),
                                ("version", s(&e.version)),
                            ])
                        })
                        .collect(),
                ),
            );
        }
    }
    Value::Object(m)
}

const LIMITATION_F6: &str = "Changes that graph-v0 does not represent (dependency crate versions, constants, macro definitions; semantic-diff.md §9) are not detected. An empty impact set means that no impact was detected, not that there is none (impact-propagation.md §6.5 F6).";

fn limitations() -> Value {
    Value::Array(vec![obj([
        ("condition", s("F6")),
        ("detail", s(LIMITATION_F6)),
    ])])
}

fn condition(id: &str, detail: String) -> Value {
    obj([("condition", s(id)), ("detail", Value::Str(detail))])
}

fn error_doc(e: &DiffError, base_raw: &[u8], head_raw: &[u8], c: &Commits) -> Value {
    let b = kd_graph::read_document(base_raw).ok();
    let h = kd_graph::read_document(head_raw).ok();
    obj([
        ("base", side_value(b.as_ref(), base_raw, &c.base)),
        ("diff", e.to_value()),
        (
            "full_revalidation",
            obj([
                ("recommended", Value::Bool(true)),
                (
                    "conditions",
                    Value::Array(vec![condition(
                        "F1",
                        format!(
                            "input error {}: the impact set was not computed (it is not empty)",
                            e.code
                        ),
                    )]),
                ),
            ]),
        ),
        ("generator", tool_value()),
        ("head", side_value(h.as_ref(), head_raw, &c.head)),
        ("impact", Value::Null),
        ("limitations", limitations()),
        ("schema", s(SCHEMA_ID)),
        ("schema_version", s(SCHEMA_VERSION)),
        ("status", s("input_error")),
    ])
}

fn seed_value(d: &SemanticDiff, p: &Propagation, key: usize) -> Value {
    match &p.entrances[key] {
        Entrance::Node(i) => {
            let e = &d.nodes[*i];
            obj([
                ("type", s("node")),
                ("class", s(e.class.as_str())),
                ("base_id", opt_s(e.base_id.as_deref())),
                ("head_id", opt_s(e.head_id.as_deref())),
                ("seeds", strs(e.seeds.iter().copied())),
            ])
        }
        Entrance::Edge(i) => {
            let e = &d.edges[*i];
            let (k, f, t) = &e.key;
            let graph = match e.class {
                diff::EdgeClass::Added => "head",
                diff::EdgeClass::Removed => "base",
                diff::EdgeClass::Changed => "both",
            };
            obj([
                ("type", s("edge")),
                ("class", s(e.class.as_str())),
                ("edge", Value::Str(format!("{f} -{}-> {t}", k.as_str()))),
                ("graph", s(graph)),
            ])
        }
        Entrance::Gap(n, scope, reason, change) => obj([
            ("type", s("gap")),
            ("node", s(&p.union.nodes[*n].id)),
            ("change", s(change)),
            ("reason", s(reason)),
            ("scope", s(scope)),
        ]),
        Entrance::Configuration(n) => obj([
            ("type", s("configuration")),
            ("node", s(&p.union.nodes[*n].id)),
            ("configuration", s(&d.head.configuration)),
        ]),
    }
}

fn edge_value(p: &Propagation, ei: usize) -> Value {
    let e = &p.union.edges[ei];
    let mut m = BTreeMap::from([
        ("edge".to_string(), s(&e.stable_id)),
        ("graph".to_string(), s(e.graph.as_str())),
        ("origin".to_string(), s(e.origin.as_str())),
        (
            "analysis".to_string(),
            s(if e.unknown.is_some() {
                "unknown"
            } else {
                "resolved"
            }),
        ),
    ]);
    if let Some(r) = e.unknown {
        m.insert("unknown_reason".into(), s(r));
    }
    Value::Object(m)
}

fn path_value(d: &SemanticDiff, p: &Propagation, path: &propagate::Path) -> Value {
    let hops = path
        .hops
        .iter()
        .map(|h| {
            let Value::Object(mut m) = edge_value(p, h.edge) else {
                unreachable!()
            };
            m.insert("direction".into(), s(h.dir.as_str()));
            m.insert("rule".into(), s(h.rule));
            m.insert("mode".into(), s(h.mode.as_str()));
            Value::Object(m)
        })
        .collect();
    obj([
        ("seed", seed_value(d, p, path.key)),
        ("hops", Value::Array(hops)),
    ])
}

fn brief(p: &Propagation, i: &propagate::Impacted) -> Value {
    let n = &p.union.nodes[i.node];
    obj([
        ("id", s(&n.id)),
        ("kind", s(n.kind.as_str())),
        ("classification", s(i.class.as_str())),
    ])
}

fn computed_doc(
    d: &SemanticDiff,
    p: &Propagation,
    base_raw: &[u8],
    head_raw: &[u8],
    c: &Commits,
) -> Value {
    let u = &p.union;
    let nodes: Vec<Value> = p
        .impacted
        .iter()
        .map(|i| {
            let n = &u.nodes[i.node];
            obj([
                ("id", s(&n.id)),
                ("kind", s(n.kind.as_str())),
                ("present_in", s(n.present.as_str())),
                ("classification", s(i.class.as_str())),
                ("depth", int(i.depth)),
                ("modes", strs(i.modes.iter().map(|m| m.as_str()))),
                ("roles", strs(i.roles.iter().copied())),
                ("unknown_reasons", strs(i.unknown_reasons.iter().copied())),
                ("path", path_value(d, p, &i.path)),
            ])
        })
        .collect();

    let of_kind = |kinds: &[NodeKind]| -> Vec<Value> {
        p.impacted
            .iter()
            .filter(|i| kinds.contains(&u.nodes[i.node].kind))
            .map(|i| brief(p, i))
            .collect()
    };
    let count = |c: Class| p.impacted.iter().filter(|i| i.class == c).count();
    let unknown_count = count(Class::Unknown);

    // Tests and proofs: reached, and the ones added by full revalidation (§6.5).
    let reached: BTreeSet<usize> = p.impacted.iter().map(|i| i.node).collect();
    let abi: Vec<Value> = p
        .impacted
        .iter()
        .filter(|i| u.nodes[i.node].kind == NodeKind::Abi)
        .map(|i| {
            let Value::Object(mut m) = brief(p, i) else {
                unreachable!()
            };
            m.insert("entrance".into(), Value::Bool(i.diff_entrance));
            Value::Object(m)
        })
        .collect();
    let ffi: Vec<Value> = p
        .unknown_edges
        .iter()
        .filter(|e| matches!(u.edges[**e].unknown, Some("ffi" | "foreign_language")))
        .map(|e| edge_value(p, *e))
        .collect();

    let mut conds = Vec::new();
    if d.configuration_changed {
        conds.push(condition(
            "F2",
            "comparability is configuration_changed".into(),
        ));
    }
    let cfg_seeds: Vec<&str> = d
        .nodes
        .iter()
        .filter(|e| e.seeds.iter().any(|x| *x == "config" || *x == "toolchain"))
        .map(|e| e.union_id())
        .collect();
    if !cfg_seeds.is_empty() {
        conds.push(condition(
            "F3",
            format!("config/toolchain seeds: {}", cfg_seeds.join(", ")),
        ));
    }
    if unknown_count > 0 {
        conds.push(condition(
            "F4",
            format!("{unknown_count} node(s) classified unknown"),
        ));
    }
    if !abi.is_empty() {
        conds.push(condition(
            "F5",
            format!("{} ABI node(s) in the impact set", abi.len()),
        ));
    }
    let recommended = !conds.is_empty();
    let additions: Vec<&str> = if recommended {
        d.head
            .nodes
            .iter()
            .filter(|n| matches!(n.kind, NodeKind::Test | NodeKind::Proof))
            .filter(|n| !reached.contains(&u.index[&n.id]))
            .map(|n| n.id.as_str())
            .collect()
    } else {
        Vec::new()
    };

    let impact = obj([
        (
            "summary",
            obj([
                ("seed", int(count(Class::Seed))),
                ("direct", int(count(Class::Direct))),
                ("transitive", int(count(Class::Transitive))),
                ("unknown", int(unknown_count)),
                ("total", int(p.impacted.len())),
                ("graph_nodes", int(u.nodes.len())),
                ("not_reached", int(u.nodes.len() - p.impacted.len())),
            ]),
        ),
        ("nodes", Value::Array(nodes)),
        (
            "related_requirements",
            Value::Array(of_kind(&[NodeKind::Requirement, NodeKind::Invariant])),
        ),
        (
            "tests_and_proofs",
            obj([
                (
                    "reached",
                    Value::Array(of_kind(&[NodeKind::Test, NodeKind::Proof])),
                ),
                ("full_revalidation_additions", strs(additions)),
            ]),
        ),
        ("abi_impacts", Value::Array(abi)),
        ("ffi_edges", Value::Array(ffi)),
        (
            "contract_impacts",
            Value::Array(of_kind(&[NodeKind::Port, NodeKind::Adapter])),
        ),
        (
            "regeneration_candidates",
            Value::Array(of_kind(&[NodeKind::Artifact])),
        ),
        (
            "unanalyzed",
            obj([
                (
                    "nodes",
                    strs(
                        p.impacted
                            .iter()
                            .filter(|i| i.class == Class::Unknown)
                            .map(|i| u.nodes[i.node].id.as_str()),
                    ),
                ),
                (
                    "edges",
                    Value::Array(p.unknown_edges.iter().map(|e| edge_value(p, *e)).collect()),
                ),
                (
                    "analysis_gaps",
                    Value::Array(
                        u.gaps
                            .iter()
                            .map(|(sc, r, g)| {
                                obj([("scope", s(sc)), ("reason", s(r)), ("graph", s(g.as_str()))])
                            })
                            .collect(),
                    ),
                ),
            ]),
        ),
    ]);

    obj([
        ("base", side_value(Some(&d.base), base_raw, &c.base)),
        ("diff", d.to_value()),
        (
            "full_revalidation",
            obj([
                ("recommended", Value::Bool(recommended)),
                ("conditions", Value::Array(conds)),
            ]),
        ),
        ("generator", tool_value()),
        ("head", side_value(Some(&d.head), head_raw, &c.head)),
        ("impact", impact),
        ("limitations", limitations()),
        ("schema", s(SCHEMA_ID)),
        ("schema_version", s(SCHEMA_VERSION)),
        ("status", s("computed")),
    ])
}
