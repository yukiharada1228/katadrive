//! Extractor v0(b) (Issue E11-07, requirements GRF-01, GRF-02): build targets
//! and the analysis configuration from `cargo metadata`, and types, variants,
//! fields and functions from a limited `syn` parse (ADR-0011 decision 1).
//!
//! The output is one graph-v0 document per configuration. The rules this
//! module decides (configuration ID, cfg evaluation, what is `unknown`, the
//! fingerprint input) are documented in `tools/graph/README.md` §9.
//!
//! Determinism: everything is collected into ordered collections and the
//! document is normalized by [`Document::to_canonical_bytes`]. Paths are made
//! relative to the given repository root; absolute paths, times and the
//! environment do not reach the output.

pub mod cargo;
pub mod cfg;
mod rust;

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};

use crate::diag::Diagnostic;
use crate::ids;
use crate::json::{self, Value};
use crate::model::{
    Analysis, AttrValue, Document, Edge, EdgeKind, Evidence, Extractor, Gap, Location, Node,
    NodeKind, Origin, UnknownReason,
};

use cargo::{Metadata, Package};
use cfg::{CfgEnv, Tri};

/// Extractor ID written to `extractors[].id` and every evidence.
pub const EXTRACTOR_ID: &str = "kd-graph-extract";
/// Version of the `syn` crate this extractor is built with. Must equal the
/// version in `Cargo.lock` (checked by a test).
pub const SYN_VERSION: &str = "3.0.10";
/// Extractor version: the rule version of this module plus the `syn` version
/// (ADR-0011 decision 2). Fingerprints of different versions are not compared
/// (graph.md §5.2).
pub const EXTRACTOR_VERSION: &str = "0.1.0-syn.3.0.10";

/// Options of one extraction (one analysis configuration).
#[derive(Debug, Clone)]
pub struct Options {
    /// Repository root. Every path in the output is relative to it.
    pub root: PathBuf,
    /// Packages to analyse. Empty = the workspace members.
    pub packages: Vec<String>,
    /// Configuration name (`[a-z0-9-]+`, CLI contract `configurations[].name`).
    pub config_name: String,
    /// Target triple (already resolved; never `host`).
    pub target: String,
    pub features: Vec<String>,
    pub default_features: bool,
    pub all_features: bool,
    /// Extra cfgs considered set: `name` or `key="value"`.
    pub cfg: Vec<String>,
    pub profile: String,
    /// Toolchain version recorded in the Config node. `None` = `channel` of
    /// `rust-toolchain.toml` at the workspace root (or `unknown`).
    pub toolchain: Option<String>,
}

#[derive(Debug)]
pub enum ExtractError {
    /// Invalid options or input outside the repository root (exit code 2).
    Usage(String),
    /// `cargo`/`rustc` failed or printed something unexpected (exit code 2).
    Cargo(String),
    /// The extracted document violates graph-v0 (an extractor defect; exit code 1).
    Invalid(Vec<Diagnostic>),
}

impl fmt::Display for ExtractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExtractError::Usage(m) | ExtractError::Cargo(m) => f.write_str(m),
            ExtractError::Invalid(d) => {
                write!(f, "extracted graph violates graph-v0:")?;
                for x in d {
                    write!(f, "\n  {x}")?;
                }
                Ok(())
            }
        }
    }
}

impl std::error::Error for ExtractError {}

/// Priority of reasons when a BuildTarget is incomplete for several reasons
/// (the node carries one reason; every reason has its own gap).
const INCOMPLETE_ORDER: [UnknownReason; 7] = [
    UnknownReason::ExtractorError,
    UnknownReason::GeneratedCode,
    UnknownReason::MacroExpansion,
    UnknownReason::PathUnresolved,
    UnknownReason::ExternalReference,
    UnknownReason::CfgFeatures,
    UnknownReason::NotAnalyzed,
];

const BODY_NOTE: &str = "function bodies (calls, paths, match arms, nested items) are not analysed by extractor v0(b); every Function node of this target is unknown (not_analyzed) and its depends_on edges come from the signature only";

/// Accumulates nodes, edges and gaps; turns them into a document.
pub struct Builder {
    root: PathBuf,
    config_id: String,
    nodes: Vec<Node>,
    index: BTreeMap<String, usize>,
    /// Node ID -> number of extra definitions with the same ID.
    duplicates: BTreeMap<String, usize>,
    edges: BTreeMap<(String, EdgeKind, String), Edge>,
    gaps: BTreeMap<(String, UnknownReason), BTreeSet<String>>,
    incomplete: BTreeMap<String, BTreeSet<UnknownReason>>,
    disabled: BTreeMap<String, BTreeSet<String>>,
}

impl Builder {
    fn new(root: PathBuf, config_id: String) -> Self {
        Builder {
            root,
            config_id,
            nodes: Vec::new(),
            index: BTreeMap::new(),
            duplicates: BTreeMap::new(),
            edges: BTreeMap::new(),
            gaps: BTreeMap::new(),
            incomplete: BTreeMap::new(),
            disabled: BTreeMap::new(),
        }
    }

    /// Repository-relative POSIX path of `p`. Paths outside the root are an
    /// input error: they cannot be written without leaking absolute paths.
    pub fn rel_path(&self, p: &Path) -> Result<String, ExtractError> {
        let abs = p.canonicalize().map_err(|e| {
            ExtractError::Usage(format!("cannot resolve a source path: {}", e.kind()))
        })?;
        let rel = abs.strip_prefix(&self.root).map_err(|_| {
            ExtractError::Usage(
                "a source or manifest file is outside the repository root (--root)".into(),
            )
        })?;
        let s = rel
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_string())
            .collect::<Vec<_>>()
            .join("/");
        if !ids::repo_path_ok(&s) {
            return Err(ExtractError::Usage(format!(
                "path '{s}' is not a valid repository path for graph-v0"
            )));
        }
        Ok(s)
    }

    fn evidence(&self, method: &str, file: &str, anchor: Option<&str>, line: i64) -> Evidence {
        Evidence {
            extractor: EXTRACTOR_ID.into(),
            method: method.into(),
            source: Location {
                path: file.into(),
                anchor: anchor.map(str::to_string),
                line_start: (line > 0).then_some(line),
                line_end: None,
            },
        }
    }

    /// Add a node. Returns `Ok(false)` without adding when the ID is invalid
    /// or already used; both cases are reported as gaps, never dropped.
    #[allow(clippy::too_many_arguments)]
    pub fn node(
        &mut self,
        parent: &str,
        id: &str,
        kind: NodeKind,
        name: &str,
        fingerprint: String,
        file: &str,
        lines: (i64, i64),
        attributes: BTreeMap<String, AttrValue>,
    ) -> Result<bool, ExtractError> {
        if let Some(problem) = ids::node_id_problem(id) {
            self.unknown_node(
                parent,
                UnknownReason::ExtractorError,
                format!("{file}: element '{id}' cannot be given a graph-v0 ID ({problem}); it is not represented"),
            );
            return Ok(false);
        }
        if self.index.contains_key(id) {
            *self.duplicates.entry(id.to_string()).or_default() += 1;
            return Ok(false);
        }
        self.index.insert(id.to_string(), self.nodes.len());
        self.nodes.push(Node {
            id: id.into(),
            kind,
            name: name.into(),
            origin: Origin::Extracted,
            analysis: Analysis::Resolved,
            fingerprint: Some(fingerprint),
            location: Some(Location {
                path: file.into(),
                anchor: None,
                line_start: Some(lines.0),
                line_end: Some(lines.1.max(lines.0)),
            }),
            attributes,
            supersedes: Vec::new(),
        });
        Ok(true)
    }

    /// Add (or merge the evidence of) an `extracted` edge.
    pub fn edge(
        &mut self,
        kind: EdgeKind,
        from: &str,
        to: &str,
        method: &str,
        file: &str,
        line: i64,
    ) {
        let ev = self.evidence(method, file, None, line);
        self.edge_with(kind, from, to, Analysis::Resolved, ev);
    }

    fn edge_with(
        &mut self,
        kind: EdgeKind,
        from: &str,
        to: &str,
        analysis: Analysis,
        ev: Evidence,
    ) {
        let config = self.config_id.clone();
        let e = self
            .edges
            .entry((from.to_string(), kind, to.to_string()))
            .or_insert_with(|| Edge {
                kind,
                from: from.into(),
                to: to.into(),
                origin: Origin::Extracted,
                analysis: analysis.clone(),
                config,
                evidence: Vec::new(),
            });
        if !e.evidence.contains(&ev) {
            e.evidence.push(ev);
        }
        if analysis != Analysis::Resolved {
            e.analysis = analysis;
        }
    }

    /// Record a gap (merged per `(scope, reason)`).
    pub fn gap(&mut self, scope: &str, reason: UnknownReason, detail: String) {
        let d = self.gaps.entry((scope.to_string(), reason)).or_default();
        if !detail.is_empty() {
            d.insert(detail);
        }
    }

    /// Mark a node `unknown` (keeping an earlier reason) and record a gap on
    /// it unless `detail` is empty (then an ancestor's gap must cover it).
    pub fn unknown_node(&mut self, id: &str, reason: UnknownReason, detail: String) {
        if let Some(&i) = self.index.get(id)
            && self.nodes[i].analysis == Analysis::Resolved
        {
            self.nodes[i].analysis = Analysis::Unknown(reason);
        }
        if !detail.is_empty() {
            self.gap(id, reason, detail);
        }
    }

    /// The BuildTarget's `contains` children may be incomplete.
    pub fn incomplete(&mut self, build: &str, reason: UnknownReason, detail: String) {
        self.incomplete
            .entry(build.to_string())
            .or_default()
            .insert(reason);
        self.gap(build, reason, detail);
    }

    /// An item kind the graph does not represent (listed, not hidden).
    pub fn not_represented(&mut self, build: &str, detail: String) {
        self.gap(
            build,
            UnknownReason::NotAnalyzed,
            format!("not represented: {detail}"),
        );
    }

    pub fn function_body_note(&mut self, build: &str) {
        self.gap(build, UnknownReason::NotAnalyzed, BODY_NOTE.into());
    }

    /// An element excluded by `#[cfg]` in this configuration.
    pub fn cfg_disabled(&mut self, build: &str, label: String) {
        self.disabled
            .entry(build.to_string())
            .or_default()
            .insert(label);
    }

    fn finish(mut self, mut doc: Document) -> Result<Document, ExtractError> {
        // Duplicated IDs: the first definition is kept and marked unknown.
        let dups = std::mem::take(&mut self.duplicates);
        for (id, extra) in dups {
            self.unknown_node(
                &id,
                UnknownReason::ExtractorError,
                format!("{} more definition(s) share this ID (e.g. cfg alternatives, impls differing only in generic arguments, or a lib and a bin with the same crate name); only the first is represented", extra),
            );
        }
        // Incomplete BuildTargets.
        let incomplete = std::mem::take(&mut self.incomplete);
        for (build, reasons) in incomplete {
            if let Some(r) = INCOMPLETE_ORDER.iter().find(|r| reasons.contains(r)) {
                self.unknown_node(&build, *r, String::new());
            }
        }
        // cfg-disabled elements as a BuildTarget attribute.
        let disabled = std::mem::take(&mut self.disabled);
        for (build, labels) in disabled {
            if let Some(&i) = self.index.get(&build) {
                self.nodes[i].attributes.insert(
                    "cfg_disabled_items".into(),
                    AttrValue::StrList(labels.into_iter().collect()),
                );
                let fp = attributes_fingerprint(&self.nodes[i].attributes);
                self.nodes[i].fingerprint = Some(fp);
            }
        }
        // Edges whose endpoints are missing would be dangling: report instead.
        let edges = std::mem::take(&mut self.edges);
        for ((from, kind, to), e) in edges {
            if self.index.contains_key(&from) && self.index.contains_key(&to) {
                doc.edges.push(e);
            } else {
                let scope = if self.index.contains_key(&from) {
                    from.clone()
                } else {
                    doc.configuration.clone()
                };
                self.gap(
                    &scope,
                    UnknownReason::ExtractorError,
                    format!(
                        "edge {from} -{}-> {to} dropped: endpoint not extracted",
                        kind.as_str()
                    ),
                );
            }
        }
        for ((scope, reason), details) in std::mem::take(&mut self.gaps) {
            let detail = if details.is_empty() {
                format!("{} (see the node's ancestors)", reason.as_str())
            } else {
                details.into_iter().collect::<Vec<_>>().join("; ")
            };
            doc.analysis_gaps.push(Gap {
                scope,
                reason,
                config: self.config_id.clone(),
                detail,
            });
        }
        doc.nodes = self.nodes;
        let bytes = doc.to_canonical_bytes();
        crate::check_bytes(&bytes).map_err(ExtractError::Invalid)?;
        doc.normalize();
        Ok(doc)
    }
}

/// Fingerprint of an attribute map: SHA-256 of its compact canonical JSON.
fn attributes_fingerprint(attrs: &BTreeMap<String, AttrValue>) -> String {
    let v = Value::Object(
        attrs
            .iter()
            .map(|(k, a)| {
                let v = match a {
                    AttrValue::Str(s) => Value::Str(s.clone()),
                    AttrValue::Int(n) => Value::Int(*n),
                    AttrValue::Bool(b) => Value::Bool(*b),
                    AttrValue::StrList(l) => {
                        Value::Array(l.iter().map(|s| Value::Str(s.clone())).collect())
                    }
                };
                (k.clone(), v)
            })
            .collect(),
    );
    crate::fingerprint(&json::to_compact_bytes(&v))
}

fn valid_config_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// Attributes of the Config node and its ID `config:<name>/<12 hex digits>`
/// (the first 12 hex digits of the attribute fingerprint), so that the same
/// name with different content never yields the same configuration ID.
pub fn config_node(opts: &Options, toolchain: &str) -> Result<Node, ExtractError> {
    if !valid_config_name(&opts.config_name) {
        return Err(ExtractError::Usage(format!(
            "configuration name '{}' must match [a-z0-9-]+",
            opts.config_name
        )));
    }
    if opts.all_features && (!opts.features.is_empty() || !opts.default_features) {
        return Err(ExtractError::Usage(
            "--all-features cannot be combined with --features or --no-default-features".into(),
        ));
    }
    let sorted = |v: &[String]| {
        let s: BTreeSet<String> = v.iter().cloned().collect();
        s.into_iter().collect::<Vec<_>>()
    };
    let attributes = BTreeMap::from([
        ("target".to_string(), AttrValue::Str(opts.target.clone())),
        (
            "features".to_string(),
            AttrValue::StrList(sorted(&opts.features)),
        ),
        ("cfg".to_string(), AttrValue::StrList(sorted(&opts.cfg))),
        ("profile".to_string(), AttrValue::Str(opts.profile.clone())),
        ("toolchain".to_string(), AttrValue::Str(toolchain.into())),
        (
            "default_features".to_string(),
            AttrValue::Bool(opts.default_features),
        ),
        (
            "all_features".to_string(),
            AttrValue::Bool(opts.all_features),
        ),
    ]);
    let fp = attributes_fingerprint(&attributes);
    let short = &fp["sha256:".len().."sha256:".len() + 12];
    Ok(Node {
        id: format!("config:{}/{short}", opts.config_name),
        kind: NodeKind::Config,
        name: format!("{} ({})", opts.config_name, opts.target),
        origin: Origin::Extracted,
        analysis: Analysis::Resolved,
        fingerprint: Some(fp),
        location: None,
        attributes,
        supersedes: Vec::new(),
    })
}

/// BuildTarget node ID (graph.md §3): `build:<package>/lib`, otherwise
/// `build:<package>/<kind>/<target name>`.
pub fn build_target_id(pkg: &str, kind: &str, name: &str) -> String {
    if kind == "lib" {
        format!("build:{pkg}/lib")
    } else {
        format!("build:{pkg}/{kind}/{name}")
    }
}

/// Run the extraction for one configuration on parsed `cargo metadata`.
pub fn extract(meta: &Metadata, opts: &Options) -> Result<Document, ExtractError> {
    let root = opts
        .root
        .canonicalize()
        .map_err(|e| ExtractError::Usage(format!("cannot resolve --root: {}", e.kind())))?;
    // Like rustup, the nearest `rust-toolchain.toml` from the workspace root
    // upwards decides; the search stops at the repository root.
    let toolchain = match &opts.toolchain {
        Some(t) => t.clone(),
        None => meta
            .workspace_root
            .canonicalize()
            .ok()
            .and_then(|ws| {
                ws.ancestors()
                    .take_while(|d| d.starts_with(&root))
                    .find_map(cargo::toolchain_channel)
            })
            .unwrap_or_else(|| "unknown".into()),
    };
    let config = config_node(opts, &toolchain)?;
    let config_id = config.id.clone();
    let mut b = Builder::new(root, config_id.clone());
    b.index.insert(config.id.clone(), 0);
    b.nodes.push(config);

    // Package selection.
    let names: Vec<String> = if opts.packages.is_empty() {
        meta.workspace_members.clone()
    } else {
        opts.packages.clone()
    };
    let mut pkgs: Vec<&Package> = Vec::new();
    for n in &names {
        match meta.packages.iter().find(|p| &p.name == n) {
            Some(p) => pkgs.push(p),
            None => {
                return Err(ExtractError::Usage(format!(
                    "package '{n}' is not in the cargo metadata of the manifest"
                )));
            }
        }
    }
    pkgs.sort_by(|a, c| a.name.cmp(&c.name));
    pkgs.dedup_by(|a, c| a.name == c.name);

    // Features per package. Every requested feature must exist in at least
    // one selected package.
    for f in &opts.features {
        if !pkgs.iter().any(|p| cargo::has_feature(p, f)) {
            return Err(ExtractError::Usage(format!(
                "no selected package has the feature '{f}'"
            )));
        }
    }
    let mut feats = BTreeMap::new();
    for p in &pkgs {
        let fs =
            cargo::resolve_features(p, &opts.features, opts.default_features, opts.all_features)?;
        feats.insert(p.name.clone(), fs);
    }
    // Lib crate name -> target index, filled while creating targets.
    let mut inputs: Vec<rust::TargetInput> = Vec::new();
    let mut lib_index: BTreeMap<String, usize> = BTreeMap::new();
    let cfg_list: BTreeSet<String> = opts.cfg.iter().cloned().collect();

    for p in &pkgs {
        let manifest = b.rel_path(&p.manifest_path)?;
        let fs = &feats[&p.name];
        let env = CfgEnv {
            features: fs.features.clone(),
            cfg: cfg_list.clone(),
            profile: opts.profile.clone(),
        };
        let mut targets = p.targets.clone();
        targets.sort_by(|a, c| (a.kind_name(), &a.name).cmp(&(c.kind_name(), &c.name)));
        for t in &targets {
            let kind = t.kind_name().to_string();
            let id = build_target_id(&p.name, &kind, &t.name);
            let src = b.rel_path(&t.src_path)?;
            let mut attrs = BTreeMap::from([
                ("package".to_string(), AttrValue::Str(p.name.clone())),
                (
                    "package_version".to_string(),
                    AttrValue::Str(p.version.clone()),
                ),
                ("target_kind".to_string(), AttrValue::Str(kind.clone())),
                ("crate_name".to_string(), AttrValue::Str(t.crate_name())),
                (
                    "crate_types".to_string(),
                    AttrValue::StrList(t.crate_types.clone()),
                ),
                ("edition".to_string(), AttrValue::Str(t.edition.clone())),
                (
                    "enabled_features".to_string(),
                    AttrValue::StrList(fs.features.iter().cloned().collect()),
                ),
                ("src_path".to_string(), AttrValue::Str(src)),
            ]);
            if let Some(layer) = &p.layer {
                attrs.insert("layer".into(), AttrValue::Str(layer.clone()));
            }
            let required_ok = t.required_features.iter().all(|f| fs.features.contains(f));
            if !t.required_features.is_empty() {
                attrs.insert(
                    "required_features".into(),
                    AttrValue::StrList(t.required_features.clone()),
                );
                attrs.insert(
                    "required_features_enabled".into(),
                    AttrValue::Bool(required_ok),
                );
            }
            let fp = attributes_fingerprint(&attrs);
            b.index.insert(id.clone(), b.nodes.len());
            b.nodes.push(Node {
                id: id.clone(),
                kind: NodeKind::BuildTarget,
                name: format!(
                    "{} ({})",
                    p.name,
                    if kind == "lib" {
                        kind.clone()
                    } else {
                        format!("{kind} {}", t.name)
                    }
                ),
                origin: Origin::Extracted,
                analysis: Analysis::Resolved,
                fingerprint: Some(fp),
                location: Some(Location {
                    path: manifest.clone(),
                    anchor: Some(kind.clone()),
                    line_start: None,
                    line_end: None,
                }),
                attributes: attrs,
                supersedes: Vec::new(),
            });
            let ev = b.evidence("cargo-metadata", &manifest, Some("package"), 0);
            b.edge_with(EdgeKind::DependsOn, &id, &config_id, Analysis::Resolved, ev);
            if !required_ok {
                continue; // not built in this configuration: nothing to analyse
            }
            match kind.as_str() {
                "lib" | "bin" => {
                    if kind == "lib" {
                        lib_index.insert(p.name.clone(), inputs.len());
                    }
                    inputs.push(rust::TargetInput {
                        build_id: id,
                        crate_name: t.crate_name(),
                        src_path: t.src_path.clone(),
                        cfg: env.clone(),
                        crates: BTreeMap::new(),
                    });
                }
                other => {
                    b.unknown_node(
                        &id,
                        UnknownReason::NotAnalyzed,
                        format!("contents of {other} targets are outside extractor v0(b) (test links are E11-04)"),
                    );
                }
            }
        }
    }

    // Crate names visible to each target, and BuildTarget -> BuildTarget
    // edges for dependencies between analysed packages.
    let lib_crate: BTreeMap<String, String> = pkgs
        .iter()
        .filter_map(|p| {
            p.targets
                .iter()
                .find(|t| t.kind_name() == "lib")
                .map(|t| (p.name.clone(), t.crate_name()))
        })
        .collect();
    for p in &pkgs {
        let fs = &feats[&p.name];
        let env = CfgEnv {
            features: fs.features.clone(),
            cfg: cfg_list.clone(),
            profile: opts.profile.clone(),
        };
        let manifest = b.rel_path(&p.manifest_path)?;
        for (idx, inp) in inputs.iter_mut().enumerate() {
            if !inp.build_id.starts_with(&format!("build:{}/", p.name)) {
                continue;
            }
            // A bin sees the lib of its own package.
            if let (Some(&li), Some(name)) = (lib_index.get(&p.name), lib_crate.get(&p.name))
                && li != idx
            {
                inp.crates.insert(name.clone(), Some(li));
            }
            for d in p.dependencies.iter().filter(|d| d.kind.is_none()) {
                if d.optional && !fs.optional_deps.contains(&d.key) {
                    continue;
                }
                let local = lib_index.get(&d.name).copied();
                inp.crates.insert(d.crate_name.clone(), local);
            }
        }
        // Edges: normal deps for lib/bin, dev deps for test/bench/example,
        // build deps for the build script.
        let mut targets = p.targets.clone();
        targets.sort_by(|a, c| (a.kind_name(), &a.name).cmp(&(c.kind_name(), &c.name)));
        for t in &targets {
            let kind = t.kind_name();
            let from = build_target_id(&p.name, kind, &t.name);
            // Bins, tests, benches and examples link the package's own lib.
            if matches!(kind, "bin" | "test" | "bench" | "example")
                && lib_crate.contains_key(&p.name)
            {
                let ev = b.evidence("cargo-metadata", &manifest, Some("lib"), 0);
                let to = build_target_id(&p.name, "lib", "");
                b.edge_with(EdgeKind::DependsOn, &from, &to, Analysis::Resolved, ev);
            }
            for d in &p.dependencies {
                let applies = match d.kind.as_deref() {
                    None => kind != "custom-build",
                    Some("dev") => matches!(kind, "test" | "bench" | "example"),
                    Some("build") => kind == "custom-build",
                    _ => false,
                };
                if !applies || (d.optional && !fs.optional_deps.contains(&d.key)) {
                    continue;
                }
                if !lib_index.contains_key(&d.name) && !pkgs.iter().any(|q| q.name == d.name) {
                    continue; // external crate: listed in the attribute below
                }
                let to = build_target_id(&d.name, "lib", "");
                let analysis = match &d.target {
                    None => Analysis::Resolved,
                    Some(spec) => match platform_matches(&env, spec, &opts.target) {
                        Tri::True => Analysis::Resolved,
                        Tri::False => continue,
                        Tri::Unknown => Analysis::Unknown(UnknownReason::CfgFeatures),
                    },
                };
                let ev = b.evidence("cargo-metadata", &manifest, Some("dependencies"), 0);
                b.edge_with(EdgeKind::DependsOn, &from, &to, analysis, ev);
            }
            let external: BTreeSet<String> = p
                .dependencies
                .iter()
                .filter(|d| d.kind.is_none())
                .filter(|d| !d.optional || fs.optional_deps.contains(&d.key))
                .filter(|d| !pkgs.iter().any(|q| q.name == d.name))
                .map(|d| d.name.clone())
                .collect();
            if !external.is_empty()
                && kind != "custom-build"
                && let Some(&i) = b.index.get(&from)
            {
                b.nodes[i].attributes.insert(
                    "external_dependencies".into(),
                    AttrValue::StrList(external.into_iter().collect()),
                );
                let fp = attributes_fingerprint(&b.nodes[i].attributes);
                b.nodes[i].fingerprint = Some(fp);
            }
        }
    }

    rust::Extractor::new(&mut b, &inputs).run()?;

    let mut doc = Document::new(config_id);
    doc.note = Some(format!(
        "Extracted by kd-graph extract (E11-07) from cargo metadata and a limited syn {SYN_VERSION} parse for configuration '{}'. Types, variants, fields and functions only; function bodies, macros, generated code and traits are reported in analysis_gaps (tools/graph/README.md section 9).",
        opts.config_name
    ));
    doc.extractors.push(Extractor {
        id: EXTRACTOR_ID.into(),
        name: "kd-graph extract: cargo metadata + syn (E11-07)".into(),
        version: EXTRACTOR_VERSION.into(),
    });
    b.finish(doc)
}

/// Whether a dependency's platform condition (`cfg(...)` or a target triple)
/// holds for the configuration.
fn platform_matches(env: &CfgEnv, spec: &str, target: &str) -> Tri {
    match spec.strip_prefix("cfg(").and_then(|s| s.strip_suffix(')')) {
        Some(inner) => match inner.parse() {
            Ok(ts) => env.eval_tokens(ts),
            Err(_) => Tri::Unknown,
        },
        None => {
            if spec == target {
                Tri::True
            } else {
                Tri::False
            }
        }
    }
}

/// Convenience: run `cargo metadata` for `manifest_path` and extract.
pub fn extract_manifest(manifest_path: &Path, opts: &Options) -> Result<Document, ExtractError> {
    let raw = cargo::run_cargo_metadata(manifest_path)?;
    let meta = cargo::parse_metadata(&raw)?;
    extract(&meta, opts)
}
