//! Typed in-memory form of a graph-v0 document (`docs/architecture/graph.md` §2–§7),
//! its conversion back to JSON, and normalization to the canonical order (§8).

use std::collections::BTreeMap;

use crate::json::{self, Value};

/// Value of `schema` (ADR-0007 decision 5.1).
pub const SCHEMA_ID: &str = "katadrive.graph";
/// The schema version this crate writes. Readers accept `0.1.z` (graph.md §10).
pub const SCHEMA_VERSION: &str = "0.1.0";

/// Node kinds (graph.md §3). Closed set; unknown kinds are input errors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NodeKind {
    Requirement,
    DomainType,
    Variant,
    Field,
    Function,
    Transition,
    Invariant,
    Port,
    Adapter,
    Abi,
    Test,
    Proof,
    Artifact,
    Config,
    BuildTarget,
}

impl NodeKind {
    pub const ALL: [NodeKind; 15] = [
        NodeKind::Requirement,
        NodeKind::DomainType,
        NodeKind::Variant,
        NodeKind::Field,
        NodeKind::Function,
        NodeKind::Transition,
        NodeKind::Invariant,
        NodeKind::Port,
        NodeKind::Adapter,
        NodeKind::Abi,
        NodeKind::Test,
        NodeKind::Proof,
        NodeKind::Artifact,
        NodeKind::Config,
        NodeKind::BuildTarget,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            NodeKind::Requirement => "Requirement",
            NodeKind::DomainType => "DomainType",
            NodeKind::Variant => "Variant",
            NodeKind::Field => "Field",
            NodeKind::Function => "Function",
            NodeKind::Transition => "Transition",
            NodeKind::Invariant => "Invariant",
            NodeKind::Port => "Port",
            NodeKind::Adapter => "Adapter",
            NodeKind::Abi => "ABI",
            NodeKind::Test => "Test",
            NodeKind::Proof => "Proof",
            NodeKind::Artifact => "Artifact",
            NodeKind::Config => "Config",
            NodeKind::BuildTarget => "BuildTarget",
        }
    }

    /// ID prefix without the colon. Kinds and prefixes are one-to-one.
    pub fn prefix(self) -> &'static str {
        match self {
            NodeKind::Requirement => "req",
            NodeKind::DomainType => "type",
            NodeKind::Variant => "variant",
            NodeKind::Field => "field",
            NodeKind::Function => "fn",
            NodeKind::Transition => "tr",
            NodeKind::Invariant => "inv",
            NodeKind::Port => "port",
            NodeKind::Adapter => "adapter",
            NodeKind::Abi => "abi",
            NodeKind::Test => "test",
            NodeKind::Proof => "proof",
            NodeKind::Artifact => "artifact",
            NodeKind::Config => "config",
            NodeKind::BuildTarget => "build",
        }
    }

    pub fn parse(s: &str) -> Option<NodeKind> {
        NodeKind::ALL.into_iter().find(|k| k.as_str() == s)
    }

    pub fn from_prefix(p: &str) -> Option<NodeKind> {
        NodeKind::ALL.into_iter().find(|k| k.prefix() == p)
    }

    /// Kind derived from an ID's prefix (`fn:a::b` -> Function).
    pub fn of_id(id: &str) -> Option<NodeKind> {
        id.split_once(':')
            .and_then(|(p, _)| NodeKind::from_prefix(p))
    }
}

/// Edge kinds (graph.md §4). Closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum EdgeKind {
    Contains,
    DependsOn,
    Refines,
    Implements,
    Verifies,
    DeclaresTransition,
    SourceState,
    TargetState,
    TriggeredBy,
    Binds,
    GeneratedFrom,
}

impl EdgeKind {
    pub const ALL: [EdgeKind; 11] = [
        EdgeKind::Contains,
        EdgeKind::DependsOn,
        EdgeKind::Refines,
        EdgeKind::Implements,
        EdgeKind::Verifies,
        EdgeKind::DeclaresTransition,
        EdgeKind::SourceState,
        EdgeKind::TargetState,
        EdgeKind::TriggeredBy,
        EdgeKind::Binds,
        EdgeKind::GeneratedFrom,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            EdgeKind::Contains => "contains",
            EdgeKind::DependsOn => "depends_on",
            EdgeKind::Refines => "refines",
            EdgeKind::Implements => "implements",
            EdgeKind::Verifies => "verifies",
            EdgeKind::DeclaresTransition => "declares_transition",
            EdgeKind::SourceState => "source_state",
            EdgeKind::TargetState => "target_state",
            EdgeKind::TriggeredBy => "triggered_by",
            EdgeKind::Binds => "binds",
            EdgeKind::GeneratedFrom => "generated_from",
        }
    }

    pub fn parse(s: &str) -> Option<EdgeKind> {
        EdgeKind::ALL.into_iter().find(|k| k.as_str() == s)
    }
}

/// Trust class (graph.md §7.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    Declared,
    Extracted,
    Inferred,
}

impl Origin {
    pub fn as_str(self) -> &'static str {
        match self {
            Origin::Declared => "declared",
            Origin::Extracted => "extracted",
            Origin::Inferred => "inferred",
        }
    }

    pub fn parse(s: &str) -> Option<Origin> {
        [Origin::Declared, Origin::Extracted, Origin::Inferred]
            .into_iter()
            .find(|o| o.as_str() == s)
    }
}

/// Analysis status (graph.md §7.2). `Unknown` carries its reason, so the
/// "reason exactly when unknown" rule holds by construction.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Analysis {
    Resolved,
    Unknown(UnknownReason),
}

/// Reasons for `analysis = unknown` (graph.md §7.2). Closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnknownReason {
    MacroExpansion,
    TraitDispatch,
    CfgFeatures,
    Ffi,
    GeneratedCode,
    ForeignLanguage,
    MethodCallUnresolved,
    PathUnresolved,
    ExternalReference,
    NotYetDefined,
    NotAnalyzed,
    ExtractorError,
}

impl UnknownReason {
    pub const ALL: [UnknownReason; 12] = [
        UnknownReason::MacroExpansion,
        UnknownReason::TraitDispatch,
        UnknownReason::CfgFeatures,
        UnknownReason::Ffi,
        UnknownReason::GeneratedCode,
        UnknownReason::ForeignLanguage,
        UnknownReason::MethodCallUnresolved,
        UnknownReason::PathUnresolved,
        UnknownReason::ExternalReference,
        UnknownReason::NotYetDefined,
        UnknownReason::NotAnalyzed,
        UnknownReason::ExtractorError,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            UnknownReason::MacroExpansion => "macro_expansion",
            UnknownReason::TraitDispatch => "trait_dispatch",
            UnknownReason::CfgFeatures => "cfg_features",
            UnknownReason::Ffi => "ffi",
            UnknownReason::GeneratedCode => "generated_code",
            UnknownReason::ForeignLanguage => "foreign_language",
            UnknownReason::MethodCallUnresolved => "method_call_unresolved",
            UnknownReason::PathUnresolved => "path_unresolved",
            UnknownReason::ExternalReference => "external_reference",
            UnknownReason::NotYetDefined => "not_yet_defined",
            UnknownReason::NotAnalyzed => "not_analyzed",
            UnknownReason::ExtractorError => "extractor_error",
        }
    }

    pub fn parse(s: &str) -> Option<UnknownReason> {
        UnknownReason::ALL.into_iter().find(|r| r.as_str() == s)
    }
}

/// Where an element is written. `line_start`/`line_end` are display-only.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Location {
    /// Repository-relative POSIX path.
    pub path: String,
    pub anchor: Option<String>,
    pub line_start: Option<i64>,
    pub line_end: Option<i64>,
}

impl Location {
    pub fn new(path: impl Into<String>) -> Self {
        Location {
            path: path.into(),
            anchor: None,
            line_start: None,
            line_end: None,
        }
    }
}

/// Attribute values: strings, integers, booleans or arrays of strings.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AttrValue {
    Str(String),
    Int(i64),
    Bool(bool),
    StrList(Vec<String>),
}

/// Why a node or an edge exists.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Evidence {
    pub extractor: String,
    pub method: String,
    pub source: Location,
}

impl Evidence {
    /// Canonical sort key (graph.md §8).
    pub fn sort_key(&self) -> (&str, &str, &str, &str, i64) {
        (
            &self.extractor,
            &self.method,
            &self.source.path,
            self.source.anchor.as_deref().unwrap_or(""),
            self.source.line_start.unwrap_or(0),
        )
    }
}

/// Declared migration information (graph.md §5.4).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Supersedes {
    pub previous_id: String,
    pub evidence: Evidence,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub name: String,
    /// `Declared` or `Extracted`; nodes are never `Inferred`.
    pub origin: Origin,
    pub analysis: Analysis,
    /// `sha256:<hex>` or `None` (= not computed; never "unchanged").
    pub fingerprint: Option<String>,
    pub location: Option<Location>,
    pub attributes: BTreeMap<String, AttrValue>,
    /// Empty means the key is absent.
    pub supersedes: Vec<Supersedes>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Edge {
    pub kind: EdgeKind,
    pub from: String,
    pub to: String,
    pub origin: Origin,
    pub analysis: Analysis,
    pub config: String,
    pub evidence: Vec<Evidence>,
}

impl Edge {
    /// Canonical sort key `(from, kind, to)` (graph.md §8). Edge kinds compare
    /// by their string form.
    pub fn sort_key(&self) -> (&str, &str, &str) {
        (&self.from, self.kind.as_str(), &self.to)
    }

    /// Stable edge identifier `<from> -<kind>-> <to>` (graph.md §2).
    pub fn stable_id(&self) -> String {
        format!("{} -{}-> {}", self.from, self.kind.as_str(), self.to)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Extractor {
    pub id: String,
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Gap {
    pub scope: String,
    pub reason: UnknownReason,
    pub config: String,
    pub detail: String,
}

/// A graph-v0 document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub schema_version: String,
    pub note: Option<String>,
    pub configuration: String,
    pub extractors: Vec<Extractor>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub analysis_gaps: Vec<Gap>,
}

impl Document {
    /// An empty document for one analysis configuration.
    pub fn new(configuration: impl Into<String>) -> Self {
        Document {
            schema_version: SCHEMA_VERSION.to_string(),
            note: None,
            configuration: configuration.into(),
            extractors: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
            analysis_gaps: Vec::new(),
        }
    }

    /// Sort every array into the canonical order of graph.md §8. Attribute
    /// arrays keep their source order except Config `features`/`cfg`, which are
    /// sorted and deduplicated. The sorts are stable and keyed only on content,
    /// so the result does not depend on the order in which elements were added.
    /// Duplicates (nodes, edges) are kept so that validation still reports them.
    pub fn normalize(&mut self) {
        self.extractors
            .sort_by(|a, b| a.id.cmp(&b.id).then_with(|| a.cmp(b)));
        for node in &mut self.nodes {
            node.supersedes
                .sort_by(|a, b| a.previous_id.cmp(&b.previous_id).then_with(|| a.cmp(b)));
            if node.kind == NodeKind::Config {
                for key in ["features", "cfg"] {
                    if let Some(AttrValue::StrList(list)) = node.attributes.get_mut(key) {
                        list.sort();
                        list.dedup();
                    }
                }
            }
        }
        // Tie-break on the full JSON form so that equal keys (duplicates) still
        // end in one order regardless of input order.
        self.nodes
            .sort_by_cached_key(|n| (n.id.clone(), node_value_bytes(n)));
        for edge in &mut self.edges {
            edge.evidence
                .sort_by(|a, b| a.sort_key().cmp(&b.sort_key()).then_with(|| a.cmp(b)));
        }
        self.edges.sort_by_cached_key(|e| {
            let (f, k, t) = e.sort_key();
            (
                f.to_string(),
                k.to_string(),
                t.to_string(),
                edge_value_bytes(e),
            )
        });
        self.analysis_gaps.sort_by(|a, b| {
            (a.scope.as_str(), a.reason.as_str())
                .cmp(&(b.scope.as_str(), b.reason.as_str()))
                .then_with(|| a.cmp(b))
        });
    }

    /// JSON value of the document as it is (no reordering).
    pub fn to_value(&self) -> Value {
        let mut m = BTreeMap::new();
        m.insert("schema".into(), Value::Str(SCHEMA_ID.into()));
        m.insert(
            "schema_version".into(),
            Value::Str(self.schema_version.clone()),
        );
        if let Some(note) = &self.note {
            m.insert("note".into(), Value::Str(note.clone()));
        }
        m.insert(
            "configuration".into(),
            Value::Str(self.configuration.clone()),
        );
        m.insert(
            "extractors".into(),
            Value::Array(self.extractors.iter().map(extractor_value).collect()),
        );
        m.insert(
            "nodes".into(),
            Value::Array(self.nodes.iter().map(node_value).collect()),
        );
        m.insert(
            "edges".into(),
            Value::Array(self.edges.iter().map(edge_value).collect()),
        );
        m.insert(
            "analysis_gaps".into(),
            Value::Array(self.analysis_gaps.iter().map(gap_value).collect()),
        );
        Value::Object(m)
    }

    /// Canonical bytes of the normalized document (graph.md §8). The document
    /// itself is not modified.
    pub fn to_canonical_bytes(&self) -> Vec<u8> {
        let mut doc = self.clone();
        doc.normalize();
        json::to_canonical_bytes(&doc.to_value())
    }
}

fn s(v: &str) -> Value {
    Value::Str(v.to_string())
}

fn extractor_value(e: &Extractor) -> Value {
    Value::Object(BTreeMap::from([
        ("id".to_string(), s(&e.id)),
        ("name".to_string(), s(&e.name)),
        ("version".to_string(), s(&e.version)),
    ]))
}

pub(crate) fn location_value(l: &Location) -> Value {
    let mut m = BTreeMap::from([("path".to_string(), s(&l.path))]);
    if let Some(a) = &l.anchor {
        m.insert("anchor".into(), s(a));
    }
    if let Some(n) = l.line_start {
        m.insert("line_start".into(), Value::Int(n));
    }
    if let Some(n) = l.line_end {
        m.insert("line_end".into(), Value::Int(n));
    }
    Value::Object(m)
}

fn evidence_value(e: &Evidence) -> Value {
    Value::Object(BTreeMap::from([
        ("extractor".to_string(), s(&e.extractor)),
        ("method".to_string(), s(&e.method)),
        ("source".to_string(), location_value(&e.source)),
    ]))
}

fn insert_analysis(m: &mut BTreeMap<String, Value>, a: &Analysis) {
    match a {
        Analysis::Resolved => {
            m.insert("analysis".into(), s("resolved"));
        }
        Analysis::Unknown(r) => {
            m.insert("analysis".into(), s("unknown"));
            m.insert("unknown_reason".into(), s(r.as_str()));
        }
    }
}

fn attr_value(a: &AttrValue) -> Value {
    match a {
        AttrValue::Str(v) => s(v),
        AttrValue::Int(n) => Value::Int(*n),
        AttrValue::Bool(b) => Value::Bool(*b),
        AttrValue::StrList(l) => Value::Array(l.iter().map(|x| s(x)).collect()),
    }
}

fn node_value(n: &Node) -> Value {
    let mut m = BTreeMap::new();
    m.insert("id".into(), s(&n.id));
    m.insert("kind".into(), s(n.kind.as_str()));
    m.insert("name".into(), s(&n.name));
    m.insert("origin".into(), s(n.origin.as_str()));
    insert_analysis(&mut m, &n.analysis);
    m.insert(
        "fingerprint".into(),
        n.fingerprint.as_deref().map_or(Value::Null, s),
    );
    m.insert(
        "location".into(),
        n.location.as_ref().map_or(Value::Null, location_value),
    );
    m.insert(
        "attributes".into(),
        Value::Object(
            n.attributes
                .iter()
                .map(|(k, v)| (k.clone(), attr_value(v)))
                .collect(),
        ),
    );
    if !n.supersedes.is_empty() {
        m.insert(
            "supersedes".into(),
            Value::Array(
                n.supersedes
                    .iter()
                    .map(|x| {
                        Value::Object(BTreeMap::from([
                            ("evidence".to_string(), evidence_value(&x.evidence)),
                            ("previous_id".to_string(), s(&x.previous_id)),
                        ]))
                    })
                    .collect(),
            ),
        );
    }
    Value::Object(m)
}

fn edge_value(e: &Edge) -> Value {
    let mut m = BTreeMap::new();
    m.insert("kind".into(), s(e.kind.as_str()));
    m.insert("from".into(), s(&e.from));
    m.insert("to".into(), s(&e.to));
    m.insert("origin".into(), s(e.origin.as_str()));
    insert_analysis(&mut m, &e.analysis);
    m.insert("config".into(), s(&e.config));
    m.insert(
        "evidence".into(),
        Value::Array(e.evidence.iter().map(evidence_value).collect()),
    );
    Value::Object(m)
}

fn gap_value(g: &Gap) -> Value {
    Value::Object(BTreeMap::from([
        ("scope".to_string(), s(&g.scope)),
        ("reason".to_string(), s(g.reason.as_str())),
        ("config".to_string(), s(&g.config)),
        ("detail".to_string(), s(&g.detail)),
    ]))
}

fn node_value_bytes(n: &Node) -> Vec<u8> {
    json::to_compact_bytes(&node_value(n))
}

fn edge_value_bytes(e: &Edge) -> Vec<u8> {
    json::to_compact_bytes(&edge_value(e))
}
