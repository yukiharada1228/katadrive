//! Semantic diff of two graph-v0 documents (`docs/architecture/semantic-diff.md`,
//! Issue E12-01). Output format `katadrive.semantic-diff` 0.1.0 (§8).
//!
//! This is the engine's implementation of the rules; the Python script
//! `scripts/impact/semantic_diff.py` is the reference used by E12-01 to check
//! the fixtures. Both must give the same bytes for every case in
//! `testdata/impact/diff-cases/` (tested in `tests/diff_cases.rs`).

use std::collections::{BTreeMap, BTreeSet};

use kd_graph::json::Value;
use kd_graph::{Analysis, Document, Edge, EdgeKind, Evidence, Node, NodeKind};

use crate::val::{int, obj, opt_s, s, strs};

pub const FORMAT: &str = "katadrive.semantic-diff";
pub const FORMAT_VERSION: &str = "0.1.0";

/// Input error (semantic-diff.md §2). No diff is produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiffError {
    pub code: &'static str,
    pub side: &'static str,
    pub detail: String,
}

impl DiffError {
    fn new(code: &'static str, side: &'static str, detail: String) -> Self {
        DiffError { code, side, detail }
    }

    /// The error document of semantic-diff.md §8 (no `nodes`/`summary`).
    pub fn to_value(&self) -> Value {
        obj([
            (
                "error",
                obj([
                    ("code", s(self.code)),
                    ("detail", s(&self.detail)),
                    ("side", s(self.side)),
                ]),
            ),
            ("format", s(FORMAT)),
            ("format_version", s(FORMAT_VERSION)),
        ])
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeClass {
    Added,
    Removed,
    Changed,
    Renamed,
    Unknown,
    Unchanged,
}

impl NodeClass {
    pub fn as_str(self) -> &'static str {
        match self {
            NodeClass::Added => "added",
            NodeClass::Removed => "removed",
            NodeClass::Changed => "changed",
            NodeClass::Renamed => "renamed",
            NodeClass::Unknown => "unknown",
            NodeClass::Unchanged => "unchanged",
        }
    }
}

#[derive(Debug, Clone)]
pub struct NodeEntry {
    pub class: NodeClass,
    pub kind: NodeKind,
    pub base_id: Option<String>,
    pub head_id: Option<String>,
    pub facets: BTreeSet<&'static str>,
    pub seeds: Vec<&'static str>,
    pub edge_source: &'static str,
    pub rename: Option<(Evidence, &'static str)>,
}

impl NodeEntry {
    /// ID of the node in the union graph (head ID, or base ID for removals).
    pub fn union_id(&self) -> &str {
        self.head_id
            .as_deref()
            .or(self.base_id.as_deref())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeRef {
    pub kind: EdgeKind,
    pub from: String,
    pub to: String,
}

impl EdgeRef {
    fn of(e: &Edge) -> Self {
        EdgeRef {
            kind: e.kind,
            from: e.from.clone(),
            to: e.to.clone(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EdgeClass {
    Added,
    Removed,
    Changed,
}

impl EdgeClass {
    pub fn as_str(self) -> &'static str {
        match self {
            EdgeClass::Added => "added",
            EdgeClass::Removed => "removed",
            EdgeClass::Changed => "changed",
        }
    }
}

#[derive(Debug, Clone)]
pub struct EdgeEntry {
    pub class: EdgeClass,
    pub facets: Vec<&'static str>,
    pub base: Option<EdgeRef>,
    pub head: Option<EdgeRef>,
    /// `(kind, from, to)` after mapping base IDs through confirmed renames.
    pub key: (EdgeKind, String, String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GapRef {
    pub scope: String,
    pub reason: &'static str,
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub code: &'static str,
    pub base_id: String,
    pub head_id: String,
    pub detail: &'static str,
}

/// A successful semantic diff, together with the two documents it was made from.
#[derive(Debug, Clone)]
pub struct SemanticDiff {
    pub base: Document,
    pub head: Document,
    pub base_sha256: String,
    pub head_sha256: String,
    /// Confirmed renames: base ID -> head ID.
    pub renames: BTreeMap<String, String>,
    pub nodes: Vec<NodeEntry>,
    pub edges: Vec<EdgeEntry>,
    pub gaps_added: Vec<GapRef>,
    pub gaps_removed: Vec<GapRef>,
    pub diagnostics: Vec<Diagnostic>,
    pub configuration_changed: bool,
    pub unchanged_total: usize,
}

/// Read and check one side (precondition P1).
pub fn load(raw: &[u8], side: &'static str) -> Result<Document, DiffError> {
    kd_graph::check_bytes(raw).map_err(|errs| {
        let codes: BTreeSet<&str> = errs.iter().map(|d| d.code.as_str()).collect();
        let list: Vec<&str> = codes.into_iter().collect();
        DiffError::new(
            "D-INVALID-GRAPH",
            side,
            format!("graph-v0 check failed: {}", list.join(", ")),
        )
    })
}

fn major_minor(v: &str) -> (&str, &str) {
    let mut it = v.split('.');
    (it.next().unwrap_or(""), it.next().unwrap_or(""))
}

/// Python `repr` of a sorted list of `(id, version)` tuples. IDs and versions
/// are restricted by the graph-v0 schema (no quotes or backslashes).
fn extractor_repr(doc: &Document) -> (Vec<(String, String)>, String) {
    let mut v: Vec<(String, String)> = doc
        .extractors
        .iter()
        .map(|e| (e.id.clone(), e.version.clone()))
        .collect();
    v.sort();
    let items: Vec<String> = v
        .iter()
        .map(|(i, ver)| format!("('{i}', '{ver}')"))
        .collect();
    let text = format!("[{}]", items.join(", "));
    (v, text)
}

/// Preconditions P2–P4 (semantic-diff.md §2).
pub fn check_preconditions(base: &Document, head: &Document) -> Result<(), DiffError> {
    if major_minor(&base.schema_version) != major_minor(&head.schema_version) {
        return Err(DiffError::new(
            "D-SCHEMA-MISMATCH",
            "both",
            format!(
                "{} {} vs {} {}",
                kd_graph::SCHEMA_ID,
                base.schema_version,
                kd_graph::SCHEMA_ID,
                head.schema_version
            ),
        ));
    }
    let (b, btext) = extractor_repr(base);
    let (h, htext) = extractor_repr(head);
    if b != h {
        return Err(DiffError::new(
            "D-EXTRACTOR-MISMATCH",
            "both",
            format!("{btext} vs {htext}"),
        ));
    }
    if base.configuration != head.configuration {
        return Err(DiffError::new(
            "D-CONFIG-MISMATCH",
            "both",
            format!("{} vs {}", base.configuration, head.configuration),
        ));
    }
    Ok(())
}

/// Split the key of an ID into (parent path, leaf) at the last `::` or `/`.
fn split_key(id: &str) -> (&str, &str) {
    let key = id.split_once(':').map_or(id, |(_, k)| k);
    let i_colon = key.rfind("::");
    let i_slash = key.rfind('/');
    let i = match (i_colon, i_slash) {
        (None, None) => return ("", key),
        (Some(a), None) => a,
        (None, Some(b)) => b,
        (Some(a), Some(b)) => a.max(b),
    };
    let sep = if key[i..].starts_with("::") { 2 } else { 1 };
    (&key[..i], &key[i + sep..])
}

pub fn id_change(previous: &str, new: &str) -> &'static str {
    let (pp, pl) = split_key(previous);
    let (np, nl) = split_key(new);
    if pp == np {
        "name"
    } else if pl == nl {
        "path"
    } else {
        "name_and_path"
    }
}

type Renames = (
    BTreeMap<String, String>,
    Vec<Diagnostic>,
    BTreeMap<String, Evidence>,
);

fn resolve_renames(base: &BTreeMap<&str, &Node>, head: &BTreeMap<&str, &Node>) -> Renames {
    let mut candidates: BTreeMap<&str, Vec<(&str, &Evidence)>> = BTreeMap::new();
    let mut diags = Vec::new();
    for (nid, node) in head {
        for sup in &node.supersedes {
            let prev = sup.previous_id.as_str();
            if !base.contains_key(prev) {
                diags.push(Diagnostic {
                    code: "W-SUPERSEDES-UNMATCHED",
                    base_id: prev.to_string(),
                    head_id: nid.to_string(),
                    detail: "previous_id is not in the base graph; the node is classified on its own",
                });
                continue;
            }
            if base.contains_key(nid) {
                diags.push(Diagnostic {
                    code: "W-SUPERSEDES-TARGET-EXISTED",
                    base_id: prev.to_string(),
                    head_id: nid.to_string(),
                    detail: "the new ID already exists in the base graph; previous_id is classified as removed",
                });
                continue;
            }
            candidates
                .entry(nid)
                .or_default()
                .push((prev, &sup.evidence));
        }
    }
    let mut renames = BTreeMap::new();
    let mut evidence = BTreeMap::new();
    for (nid, cands) in candidates {
        if cands.len() > 1 {
            for (prev, _) in cands {
                diags.push(Diagnostic {
                    code: "W-SUPERSEDES-MERGE",
                    base_id: prev.to_string(),
                    head_id: nid.to_string(),
                    detail: "several base nodes are superseded by one node; no rename is confirmed",
                });
            }
            continue;
        }
        let (prev, ev) = cands[0];
        renames.insert(prev.to_string(), nid.to_string());
        evidence.insert(prev.to_string(), ev.clone());
    }
    (renames, diags, evidence)
}

fn loc_key(n: &Node) -> (Option<&str>, Option<&str>) {
    match &n.location {
        None => (None, None),
        Some(l) => (Some(l.path.as_str()), l.anchor.as_deref()),
    }
}

fn analysis_key(a: &Analysis) -> (&'static str, Option<&'static str>) {
    match a {
        Analysis::Resolved => ("resolved", None),
        Analysis::Unknown(r) => ("unknown", Some(r.as_str())),
    }
}

fn node_facets(b: &Node, h: &Node) -> BTreeSet<&'static str> {
    let mut f = BTreeSet::new();
    match (&b.fingerprint, &h.fingerprint) {
        (Some(x), Some(y)) if x != y => {
            f.insert("fingerprint");
        }
        (Some(_), Some(_)) => {}
        _ => {
            f.insert("fingerprint_unavailable");
        }
    }
    if b.attributes != h.attributes {
        f.insert("attributes");
    }
    if b.origin != h.origin {
        f.insert("origin");
    }
    if analysis_key(&b.analysis) != analysis_key(&h.analysis) {
        f.insert("analysis");
    }
    if matches!(b.analysis, Analysis::Unknown(_)) || matches!(h.analysis, Analysis::Unknown(_)) {
        f.insert("analysis_unknown");
    }
    if loc_key(b) != loc_key(h) {
        f.insert("relocated");
    }
    f
}

const CONTENT_FACETS: [&str; 4] = ["fingerprint", "attributes", "origin", "analysis"];
const BODY_FACETS: [&str; 4] = [
    "fingerprint",
    "fingerprint_unavailable",
    "analysis",
    "origin",
];

fn kind_seeds(kind: NodeKind) -> Vec<&'static str> {
    match kind {
        NodeKind::Requirement => vec!["requirement"],
        NodeKind::DomainType | NodeKind::Variant | NodeKind::Field => vec!["type"],
        NodeKind::Transition => vec!["transition"],
        NodeKind::Invariant => vec!["invariant"],
        NodeKind::Port | NodeKind::Adapter => vec!["contract"],
        NodeKind::Abi => vec!["abi"],
        NodeKind::Test => vec!["test"],
        NodeKind::Proof => vec!["proof"],
        NodeKind::Artifact => vec!["artifact"],
        NodeKind::BuildTarget => vec!["build"],
        NodeKind::Function => vec!["function_body", "function_signature"],
        NodeKind::Config => vec!["config", "toolchain"],
    }
}

/// Seeds of a node entry (semantic-diff.md §5).
fn seeds_for(
    kind: NodeKind,
    cls: NodeClass,
    pair: Option<(&Node, &Node)>,
    facets: &BTreeSet<&'static str>,
) -> Vec<&'static str> {
    let (b, h) = match pair {
        Some(p) if !matches!(cls, NodeClass::Added | NodeClass::Removed) => p,
        _ => return kind_seeds(kind),
    };
    let has_body = BODY_FACETS.iter().any(|x| facets.contains(x));
    let mut seeds = BTreeSet::new();
    match kind {
        NodeKind::Function => {
            if b.attributes.get("signature") != h.attributes.get("signature") {
                seeds.insert("function_signature");
            }
            if has_body {
                seeds.insert("function_body");
            }
            if cls == NodeClass::Renamed {
                seeds.insert("function_signature");
            }
            if seeds.is_empty() {
                seeds.insert("function_body");
            }
        }
        NodeKind::Config => {
            let keys: BTreeSet<&String> = b.attributes.keys().chain(h.attributes.keys()).collect();
            for k in keys {
                if b.attributes.get(k) != h.attributes.get(k) {
                    seeds.insert(if k == "toolchain" {
                        "toolchain"
                    } else {
                        "config"
                    });
                }
            }
            if has_body && seeds.is_empty() {
                seeds.insert("config");
            }
            if cls == NodeClass::Renamed && seeds.is_empty() {
                seeds.insert("config");
            }
        }
        _ => return kind_seeds(kind),
    }
    seeds.into_iter().collect()
}

fn classify_nodes(
    base: &BTreeMap<&str, &Node>,
    head: &BTreeMap<&str, &Node>,
    renames: &BTreeMap<String, String>,
    rename_ev: &BTreeMap<String, Evidence>,
) -> Vec<NodeEntry> {
    let targets: BTreeSet<&str> = renames.values().map(String::as_str).collect();
    let mut out = Vec::new();
    let mut pairs: Vec<(&str, &str, bool)> = Vec::new();
    for (bid, n) in base {
        if let Some(hid) = renames.get(*bid) {
            pairs.push((bid, hid, true));
        } else if head.contains_key(bid) {
            pairs.push((bid, bid, false));
        } else {
            out.push(NodeEntry {
                class: NodeClass::Removed,
                kind: n.kind,
                base_id: Some(bid.to_string()),
                head_id: None,
                facets: BTreeSet::new(),
                seeds: seeds_for(n.kind, NodeClass::Removed, None, &BTreeSet::new()),
                edge_source: "base",
                rename: None,
            });
        }
    }
    for (hid, n) in head {
        if !base.contains_key(hid) && !targets.contains(hid) {
            out.push(NodeEntry {
                class: NodeClass::Added,
                kind: n.kind,
                base_id: None,
                head_id: Some(hid.to_string()),
                facets: BTreeSet::new(),
                seeds: seeds_for(n.kind, NodeClass::Added, None, &BTreeSet::new()),
                edge_source: "head",
                rename: None,
            });
        }
    }
    for (bid, hid, renamed) in pairs {
        let (b, h) = (base[bid], head[hid]);
        let facets = node_facets(b, h);
        let cls = if renamed {
            NodeClass::Renamed
        } else if CONTENT_FACETS.iter().any(|x| facets.contains(x)) {
            NodeClass::Changed
        } else if facets.contains("fingerprint_unavailable") || facets.contains("analysis_unknown")
        {
            NodeClass::Unknown
        } else {
            NodeClass::Unchanged
        };
        if cls == NodeClass::Unchanged && !facets.contains("relocated") {
            continue;
        }
        let seeds = if cls == NodeClass::Unchanged {
            Vec::new()
        } else {
            seeds_for(h.kind, cls, Some((b, h)), &facets)
        };
        let rename = renamed.then(|| (rename_ev[bid].clone(), id_change(bid, hid)));
        out.push(NodeEntry {
            class: cls,
            kind: h.kind,
            base_id: Some(bid.to_string()),
            head_id: Some(hid.to_string()),
            facets,
            seeds,
            edge_source: "both",
            rename,
        });
    }
    out.sort_by(|a, b| {
        (a.union_id(), a.base_id.as_deref().unwrap_or(""))
            .cmp(&(b.union_id(), b.base_id.as_deref().unwrap_or("")))
    });
    out
}

fn map_id<'a>(renames: &'a BTreeMap<String, String>, id: &'a str) -> &'a str {
    renames.get(id).map_or(id, String::as_str)
}

fn classify_edges(
    base: &Document,
    head: &Document,
    renames: &BTreeMap<String, String>,
) -> Vec<EdgeEntry> {
    type Key = (EdgeKind, String, String);
    let b: BTreeMap<Key, &Edge> = base
        .edges
        .iter()
        .map(|e| {
            (
                (
                    e.kind,
                    map_id(renames, &e.from).to_string(),
                    map_id(renames, &e.to).to_string(),
                ),
                e,
            )
        })
        .collect();
    let h: BTreeMap<Key, &Edge> = head
        .edges
        .iter()
        .map(|e| ((e.kind, e.from.clone(), e.to.clone()), e))
        .collect();
    let mut keys: Vec<&Key> = b
        .keys()
        .chain(h.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    keys.sort_by(|x, y| (&x.1, x.0.as_str(), &x.2).cmp(&(&y.1, y.0.as_str(), &y.2)));
    let mut out = Vec::new();
    for key in keys {
        let (be, he) = (b.get(key), h.get(key));
        let (class, facets) = match (be, he) {
            (None, _) => (EdgeClass::Added, Vec::new()),
            (_, None) => (EdgeClass::Removed, Vec::new()),
            (Some(x), Some(y)) => {
                let mut f = Vec::new();
                if x.origin != y.origin {
                    f.push("origin");
                }
                if analysis_key(&x.analysis) != analysis_key(&y.analysis) {
                    f.push("analysis");
                }
                if f.is_empty() {
                    continue;
                }
                (EdgeClass::Changed, f)
            }
        };
        out.push(EdgeEntry {
            class,
            facets,
            base: be.map(|e| EdgeRef::of(e)),
            head: he.map(|e| EdgeRef::of(e)),
            key: key.clone(),
        });
    }
    out
}

fn diff_gaps(
    base: &Document,
    head: &Document,
    renames: &BTreeMap<String, String>,
) -> (Vec<GapRef>, Vec<GapRef>) {
    let b: BTreeMap<(String, &str), &str> = base
        .analysis_gaps
        .iter()
        .map(|g| {
            (
                (map_id(renames, &g.scope).to_string(), g.reason.as_str()),
                g.scope.as_str(),
            )
        })
        .collect();
    let h: BTreeSet<(String, &str)> = head
        .analysis_gaps
        .iter()
        .map(|g| (g.scope.clone(), g.reason.as_str()))
        .collect();
    let added = h
        .iter()
        .filter(|k| !b.contains_key(*k))
        .map(|(sc, r)| GapRef {
            scope: sc.clone(),
            reason: r,
        })
        .collect();
    let removed = b
        .iter()
        .filter(|(k, _)| !h.contains(*k))
        .map(|((_, r), orig)| GapRef {
            scope: orig.to_string(),
            reason: r,
        })
        .collect();
    (added, removed)
}

/// Compute the semantic diff of two raw graph-v0 documents.
pub fn semantic_diff(base_raw: &[u8], head_raw: &[u8]) -> Result<SemanticDiff, DiffError> {
    let base = load(base_raw, "base")?;
    let head = load(head_raw, "head")?;
    check_preconditions(&base, &head)?;
    let bmap: BTreeMap<&str, &Node> = base.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let hmap: BTreeMap<&str, &Node> = head.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let (renames, mut diagnostics, rename_ev) = resolve_renames(&bmap, &hmap);
    let nodes = classify_nodes(&bmap, &hmap, &renames, &rename_ev);
    let edges = classify_edges(&base, &head, &renames);
    let (gaps_added, gaps_removed) = diff_gaps(&base, &head, &renames);
    let configuration_changed = nodes.iter().any(|e| {
        e.class == NodeClass::Changed && e.head_id.as_deref() == Some(head.configuration.as_str())
    });
    let listed: BTreeSet<&str> = nodes
        .iter()
        .flat_map(|e| [e.base_id.as_deref(), e.head_id.as_deref()])
        .flatten()
        .collect();
    let unchanged_listed = nodes
        .iter()
        .filter(|e| e.class == NodeClass::Unchanged)
        .count();
    let unchanged_unlisted = bmap
        .keys()
        .filter(|id| hmap.contains_key(*id) && !listed.contains(*id))
        .count();
    diagnostics
        .sort_by(|a, b| (a.code, &a.head_id, &a.base_id).cmp(&(b.code, &b.head_id, &b.base_id)));
    Ok(SemanticDiff {
        base_sha256: kd_graph::graph_digest(base_raw),
        head_sha256: kd_graph::graph_digest(head_raw),
        unchanged_total: unchanged_listed + unchanged_unlisted,
        base,
        head,
        renames,
        nodes,
        edges,
        gaps_added,
        gaps_removed,
        diagnostics,
        configuration_changed,
    })
}

/// Same as [`semantic_diff`] but returns the diff document of semantic-diff.md
/// §8 (the error document on input errors).
pub fn semantic_diff_value(base_raw: &[u8], head_raw: &[u8]) -> Result<Value, Value> {
    semantic_diff(base_raw, head_raw)
        .map(|d| d.to_value())
        .map_err(|e| e.to_value())
}

fn side_value(doc: &Document, sha: &str) -> Value {
    let mut ext: Vec<(&str, &str)> = doc
        .extractors
        .iter()
        .map(|e| (e.id.as_str(), e.version.as_str()))
        .collect();
    ext.sort();
    obj([
        ("configuration", s(&doc.configuration)),
        (
            "extractors",
            Value::Array(
                ext.into_iter()
                    .map(|(i, v)| obj([("id", s(i)), ("version", s(v))]))
                    .collect(),
            ),
        ),
        ("graph_sha256", s(sha)),
        ("schema", s(kd_graph::SCHEMA_ID)),
        ("schema_version", s(&doc.schema_version)),
    ])
}

fn edge_ref_value(e: &Option<EdgeRef>) -> Value {
    match e {
        None => Value::Null,
        Some(e) => obj([
            ("from", s(&e.from)),
            ("kind", s(e.kind.as_str())),
            ("to", s(&e.to)),
        ]),
    }
}

fn gaps_value(g: &[GapRef]) -> Value {
    Value::Array(
        g.iter()
            .map(|x| obj([("reason", s(x.reason)), ("scope", s(&x.scope))]))
            .collect(),
    )
}

impl SemanticDiff {
    pub fn to_value(&self) -> Value {
        let nodes = self
            .nodes
            .iter()
            .map(|e| {
                let mut m: BTreeMap<String, Value> = BTreeMap::new();
                m.insert("base_id".into(), opt_s(e.base_id.as_deref()));
                m.insert("class".into(), s(e.class.as_str()));
                m.insert("edge_source".into(), s(e.edge_source));
                m.insert("facets".into(), strs(e.facets.iter().copied()));
                m.insert("head_id".into(), opt_s(e.head_id.as_deref()));
                m.insert("kind".into(), s(e.kind.as_str()));
                m.insert("seeds".into(), strs(e.seeds.iter().copied()));
                if let Some((ev, change)) = &e.rename {
                    m.insert(
                        "rename".into(),
                        obj([
                            ("evidence", crate::val::evidence(ev)),
                            ("id_change", s(change)),
                        ]),
                    );
                }
                Value::Object(m)
            })
            .collect();
        let edges = self
            .edges
            .iter()
            .map(|e| {
                obj([
                    ("base", edge_ref_value(&e.base)),
                    ("class", s(e.class.as_str())),
                    ("facets", strs(e.facets.iter().copied())),
                    ("head", edge_ref_value(&e.head)),
                ])
            })
            .collect();
        let diags = self
            .diagnostics
            .iter()
            .map(|d| {
                obj([
                    ("base_id", s(&d.base_id)),
                    ("code", s(d.code)),
                    ("detail", s(d.detail)),
                    ("head_id", s(&d.head_id)),
                ])
            })
            .collect();
        let count = |c: NodeClass| self.nodes.iter().filter(|e| e.class == c).count();
        let ecount = |c: EdgeClass| self.edges.iter().filter(|e| e.class == c).count();
        obj([
            (
                "analysis_gaps",
                obj([
                    ("added", gaps_value(&self.gaps_added)),
                    ("removed", gaps_value(&self.gaps_removed)),
                ]),
            ),
            ("base", side_value(&self.base, &self.base_sha256)),
            (
                "comparability",
                s(if self.configuration_changed {
                    "configuration_changed"
                } else {
                    "comparable"
                }),
            ),
            ("diagnostics", Value::Array(diags)),
            ("edges", Value::Array(edges)),
            ("format", s(FORMAT)),
            ("format_version", s(FORMAT_VERSION)),
            ("head", side_value(&self.head, &self.head_sha256)),
            ("nodes", Value::Array(nodes)),
            (
                "summary",
                obj([
                    (
                        "edges",
                        obj([
                            ("added", int(ecount(EdgeClass::Added))),
                            ("changed", int(ecount(EdgeClass::Changed))),
                            ("removed", int(ecount(EdgeClass::Removed))),
                        ]),
                    ),
                    (
                        "nodes",
                        obj([
                            ("added", int(count(NodeClass::Added))),
                            ("changed", int(count(NodeClass::Changed))),
                            ("removed", int(count(NodeClass::Removed))),
                            ("renamed", int(count(NodeClass::Renamed))),
                            ("unchanged", int(self.unchanged_total)),
                            ("unknown", int(count(NodeClass::Unknown))),
                        ]),
                    ),
                ]),
            ),
        ])
    }

    /// True when the diff has an entrance (semantic-diff.md §5, impact-propagation.md G2).
    pub fn has_entrance(&self) -> bool {
        self.nodes.iter().any(|e| !e.seeds.is_empty())
            || !self.edges.is_empty()
            || !self.gaps_added.is_empty()
            || !self.gaps_removed.is_empty()
    }
}
