//! Typed impact propagation (`docs/architecture/impact-propagation.md`, E12-02,
//! version 0.1.1). Rule IDs in this file are the IDs of that document.
//!
//! The propagation runs on a state graph whose states are `(node, mode)`.
//! Two breadth-first searches are made over it:
//!
//! - phase 1 (`certain`): from the resolved entrances (C0 seeds, resolved edge
//!   entrances, relocations) over resolved, non-inferred edges, never expanding
//!   from an unanalyzed node or a node inside an analysis gap. A node reached
//!   here is `direct` (1 edge) or `transitive` (2 or more) (§5 C1, C2).
//! - phase 2 (`all`): from every entrance, including the unknown ones (U1, G2,
//!   G3, CF1) and over `unknown` edges (U2). It decides the impact set and the
//!   modes. A node reached only here is `unknown` (§5 C3, C4).
//!
//! Both searches keep a visited set of states (§8 ST1), never stop on depth or
//! count (ST4), and choose the main evidence path deterministically (§9).
//! Only ordered collections are used.

use std::collections::{BTreeMap, BTreeSet};

use kd_graph::{Analysis, Edge, EdgeKind, NodeKind, Origin};

use crate::diff::{EdgeClass, NodeClass, SemanticDiff};

/// Expansion mode (§2.3). `L` is internal: a node whose location alone changed
/// is used only to reach generated artifacts through `E-GEN-R` (§4.1) and is
/// not itself part of the impact set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Mode {
    S,
    A,
    P,
    R,
    B,
    T,
    L,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::S => "S",
            Mode::A => "A",
            Mode::P => "P",
            Mode::R => "R",
            Mode::B => "B",
            Mode::T => "T",
            Mode::L => "L",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dir {
    Reverse,
    Forward,
}

impl Dir {
    pub fn as_str(self) -> &'static str {
        match self {
            Dir::Reverse => "reverse",
            Dir::Forward => "forward",
        }
    }
}

/// Classification (§5). Ordered from the most to the least certain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Class {
    Seed,
    Direct,
    Transitive,
    Unknown,
}

impl Class {
    pub fn as_str(self) -> &'static str {
        match self {
            Class::Seed => "seed",
            Class::Direct => "direct",
            Class::Transitive => "transitive",
            Class::Unknown => "unknown",
        }
    }
}

/// Which graph a node or an edge comes from (§2.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Source {
    Base,
    Head,
    Both,
}

impl Source {
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Base => "base",
            Source::Head => "head",
            Source::Both => "both",
        }
    }

    fn add(self, other: Source) -> Source {
        if self == other { self } else { Source::Both }
    }
}

#[derive(Debug, Clone)]
pub struct UNode {
    pub id: String,
    pub kind: NodeKind,
    pub present: Source,
    /// `unknown_reason` when the node is `analysis: unknown` in either graph.
    pub unanalyzed: Option<&'static str>,
    /// The first (by `(scope, reason)`) analysis gap the node lies in (G1).
    pub gap: Option<(String, &'static str)>,
}

impl UNode {
    /// Not analyzed or inside an analysis gap: K-UNK applies.
    pub fn uncertain(&self) -> bool {
        self.unanalyzed.is_some() || self.gap.is_some()
    }
}

#[derive(Debug, Clone)]
pub struct UEdge {
    pub kind: EdgeKind,
    pub from: usize,
    pub to: usize,
    pub stable_id: String,
    pub graph: Source,
    pub origin: Origin,
    /// `unknown_reason` when the edge is `analysis: unknown` in either graph.
    pub unknown: Option<&'static str>,
}

/// Union of the base graph (renames applied) and the head graph (§2.2).
#[derive(Debug, Clone)]
pub struct Union {
    pub nodes: Vec<UNode>,
    pub index: BTreeMap<String, usize>,
    /// Sorted by stable ID, so an index comparison is a stable-ID comparison.
    pub edges: Vec<UEdge>,
    pub edge_index: BTreeMap<(EdgeKind, usize, usize), usize>,
    pub incoming: Vec<Vec<usize>>,
    pub outgoing: Vec<Vec<usize>>,
    /// `(scope, reason, graph)` of every analysis gap in either graph.
    pub gaps: Vec<(String, &'static str, Source)>,
}

fn reason_of(a: &Analysis) -> Option<&'static str> {
    match a {
        Analysis::Resolved => None,
        Analysis::Unknown(r) => Some(r.as_str()),
    }
}

impl Union {
    pub fn build(d: &SemanticDiff) -> Union {
        let map = |id: &str| d.renames.get(id).cloned().unwrap_or_else(|| id.to_string());
        let mut nodes: BTreeMap<String, UNode> = BTreeMap::new();
        let mut add_node = |id: String, n: &kd_graph::Node, src: Source, head: bool| {
            let reason = reason_of(&n.analysis);
            let e = nodes.entry(id.clone()).or_insert(UNode {
                id,
                kind: n.kind,
                present: src,
                unanalyzed: None,
                gap: None,
            });
            e.present = e.present.add(src);
            if head {
                e.kind = n.kind;
            }
            // Prefer the head graph's reason when both are unknown.
            if reason.is_some() && (head || e.unanalyzed.is_none()) {
                e.unanalyzed = reason;
            }
        };
        for n in &d.base.nodes {
            add_node(map(&n.id), n, Source::Base, false);
        }
        for n in &d.head.nodes {
            add_node(n.id.clone(), n, Source::Head, true);
        }
        let mut nodes: Vec<UNode> = nodes.into_values().collect();
        let index: BTreeMap<String, usize> = nodes
            .iter()
            .enumerate()
            .map(|(i, n)| (n.id.clone(), i))
            .collect();

        struct Acc {
            graph: Source,
            inferred: bool,
            head_origin: Option<Origin>,
            base_origin: Option<Origin>,
            head_unknown: Option<&'static str>,
            base_unknown: Option<&'static str>,
        }
        let mut acc: BTreeMap<(EdgeKind, String, String), Acc> = BTreeMap::new();
        let mut add_edge = |e: &Edge, from: String, to: String, head: bool| {
            let src = if head { Source::Head } else { Source::Base };
            let a = acc.entry((e.kind, from, to)).or_insert(Acc {
                graph: src,
                inferred: false,
                head_origin: None,
                base_origin: None,
                head_unknown: None,
                base_unknown: None,
            });
            a.graph = a.graph.add(src);
            a.inferred |= e.origin == Origin::Inferred;
            if head {
                a.head_origin = Some(e.origin);
                a.head_unknown = reason_of(&e.analysis);
            } else {
                a.base_origin = Some(e.origin);
                a.base_unknown = reason_of(&e.analysis);
            }
        };
        for e in &d.base.edges {
            add_edge(e, map(&e.from), map(&e.to), false);
        }
        for e in &d.head.edges {
            add_edge(e, e.from.clone(), e.to.clone(), true);
        }
        let mut edges: Vec<UEdge> = acc
            .into_iter()
            .filter(|((_, f, t), _)| f != t) // self-loops are not used (§2.2, ST6)
            .map(|((kind, f, t), a)| UEdge {
                kind,
                stable_id: format!("{f} -{}-> {t}", kind.as_str()),
                from: index[&f],
                to: index[&t],
                graph: a.graph,
                origin: if a.inferred {
                    Origin::Inferred
                } else {
                    a.head_origin.or(a.base_origin).unwrap_or(Origin::Extracted)
                },
                unknown: a.head_unknown.or(a.base_unknown),
            })
            .collect();
        edges.sort_by(|x, y| x.stable_id.cmp(&y.stable_id));
        let mut incoming = vec![Vec::new(); nodes.len()];
        let mut outgoing = vec![Vec::new(); nodes.len()];
        let mut edge_index = BTreeMap::new();
        for (i, e) in edges.iter().enumerate() {
            outgoing[e.from].push(i);
            incoming[e.to].push(i);
            edge_index.insert((e.kind, e.from, e.to), i);
        }

        // Analysis gaps and their `contains` descendants (G1).
        let mut gaps: BTreeMap<(String, &'static str), Source> = BTreeMap::new();
        for g in &d.base.analysis_gaps {
            let k = (map(&g.scope), g.reason.as_str());
            let e = gaps.entry(k).or_insert(Source::Base);
            *e = e.add(Source::Base);
        }
        for g in &d.head.analysis_gaps {
            let k = (g.scope.clone(), g.reason.as_str());
            let e = gaps.entry(k).or_insert(Source::Head);
            *e = e.add(Source::Head);
        }
        for (scope, reason) in gaps.keys() {
            let Some(&start) = index.get(scope) else {
                continue;
            };
            let mut stack = vec![start];
            let mut seen = BTreeSet::from([start]);
            while let Some(n) = stack.pop() {
                if nodes[n].gap.is_none() {
                    nodes[n].gap = Some((scope.clone(), reason));
                }
                for &ei in &outgoing[n] {
                    let e = &edges[ei];
                    if e.kind == EdgeKind::Contains && seen.insert(e.to) {
                        stack.push(e.to);
                    }
                }
            }
        }
        Union {
            nodes,
            index,
            edges,
            edge_index,
            incoming,
            outgoing,
            gaps: gaps.into_iter().map(|((s, r), g)| (s, r, g)).collect(),
        }
    }
}

/// The rule applied when `node` (in `mode`) is reached and the edge is followed
/// against its direction (`to` -> `from`). §3.1, §3.2.
fn reverse_rule(
    kind: EdgeKind,
    mode: Mode,
    to: NodeKind,
    from: NodeKind,
) -> Option<(&'static str, Mode)> {
    use Mode::*;
    let sap = matches!(mode, S | A | P);
    match kind {
        EdgeKind::Contains if sap => {
            if matches!(to, NodeKind::Variant | NodeKind::Field) {
                Some(("E-CON-R1", A))
            } else if from == NodeKind::BuildTarget {
                Some(("E-CON-R2", B))
            } else {
                None // E-CON-R0
            }
        }
        EdgeKind::DependsOn if sap || mode == B => {
            if to == NodeKind::Config {
                Some(("E-DEP-R1", S))
            } else if from == NodeKind::BuildTarget {
                Some(("E-DEP-R2", B))
            } else {
                Some(("E-DEP-R3", A))
            }
        }
        EdgeKind::Refines if matches!(mode, S | A) => Some(("E-REF-R", A)),
        EdgeKind::Implements if sap => Some(("E-IMP-R", A)),
        EdgeKind::Verifies if sap || mode == R => Some(("E-VER-R", T)),
        EdgeKind::DeclaresTransition if sap => Some(("E-DTR-R", A)),
        EdgeKind::SourceState | EdgeKind::TargetState | EdgeKind::TriggeredBy if sap => {
            Some(("E-STA-R", A))
        }
        EdgeKind::Binds if sap => Some(("E-BND-R", A)),
        EdgeKind::GeneratedFrom => Some(("E-GEN-R", T)), // every mode, including L
        _ => None,
    }
}

/// The rule applied when the edge is followed in its direction (`from` -> `to`).
fn forward_rule(kind: EdgeKind, mode: Mode, from: NodeKind) -> Option<(&'static str, Mode)> {
    use Mode::*;
    let sap = matches!(mode, S | A | P);
    match kind {
        EdgeKind::Contains if mode == S && from == NodeKind::BuildTarget => Some(("E-CON-F1", A)),
        EdgeKind::Refines if sap => Some(("E-REF-F", P)),
        EdgeKind::Refines if mode == R => Some(("E-REF-F", R)),
        EdgeKind::Implements if sap || mode == R => Some(("E-IMP-F", R)),
        EdgeKind::Verifies if mode == S => Some(("E-VER-F", T)),
        EdgeKind::DeclaresTransition if sap => Some(("E-DTR-F", R)),
        EdgeKind::Binds if sap => {
            if from == NodeKind::Adapter {
                Some(("E-BND-F", R))
            } else {
                Some(("E-BND-F", A))
            }
        }
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Hop {
    pub edge: usize,
    pub dir: Dir,
    pub mode: Mode,
    pub rule: &'static str,
}

/// A transition of the state graph.
#[derive(Debug, Clone, Copy)]
struct Trans {
    hop: Hop,
    to: usize,
    /// The edge is resolved and not inferred.
    certain_edge: bool,
}

/// What started a path (§9 `seed`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Entrance {
    /// Index into `diff.nodes` (seeds, unknown nodes and relocations).
    Node(usize),
    /// Index into `diff.edges`.
    Edge(usize),
    /// Analysis gap (G2, G3): entrance node, gap scope, reason,
    /// `added`/`removed`/`present`.
    Gap(usize, String, &'static str, &'static str),
    /// Configuration change (CF1): entrance node.
    Configuration(usize),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Path {
    /// Position of the entrance in the deterministic entrance order (§9).
    pub key: usize,
    pub hops: Vec<Hop>,
}

impl Path {
    fn cmp_key(&self) -> (usize, usize, &[Hop]) {
        (self.hops.len(), self.key, &self.hops)
    }
}

type State = (usize, Mode);

/// Result for one node of the impact set.
#[derive(Debug, Clone)]
pub struct Impacted {
    pub node: usize,
    pub class: Class,
    pub depth: usize,
    pub modes: BTreeSet<Mode>,
    pub roles: BTreeSet<&'static str>,
    pub unknown_reasons: BTreeSet<&'static str>,
    pub path: Path,
    /// Whether the node is an entrance of the diff (any `nodes[]` with seeds).
    pub diff_entrance: bool,
}

#[derive(Debug, Clone)]
pub struct Propagation {
    pub union: Union,
    pub entrances: Vec<Entrance>,
    pub impacted: Vec<Impacted>,
    /// Unknown edges followed by the propagation (U2, X3), by edge index.
    pub unknown_edges: BTreeSet<usize>,
    pub config_expansion: bool,
}

struct Init {
    state: State,
    path: Path,
    certain: bool,
    reasons: BTreeSet<&'static str>,
}

struct Engine<'a> {
    diff: &'a SemanticDiff,
    u: &'a Union,
}

impl Engine<'_> {
    fn kind(&self, n: usize) -> NodeKind {
        self.u.nodes[n].kind
    }

    /// §3.3: K-UNK > K-ABI > K-TERM.
    fn overwrite(&self, n: usize, mode: Mode) -> Mode {
        let node = &self.u.nodes[n];
        if node.uncertain() || node.kind == NodeKind::Abi {
            Mode::S
        } else if matches!(
            node.kind,
            NodeKind::Test | NodeKind::Proof | NodeKind::Artifact
        ) {
            Mode::T
        } else {
            mode
        }
    }

    fn successors(&self, (n, mode): State) -> Vec<Trans> {
        let mut out = Vec::new();
        for &ei in &self.u.incoming[n] {
            let e = &self.u.edges[ei];
            let rule = if mode == Mode::L {
                (e.kind == EdgeKind::GeneratedFrom).then_some(("E-GEN-R", Mode::T))
            } else if e.unknown.is_some() {
                Some(("E-UNK", Mode::S))
            } else {
                reverse_rule(e.kind, mode, self.kind(e.to), self.kind(e.from))
            };
            if let Some((rule, m)) = rule {
                out.push(self.trans(ei, Dir::Reverse, e.from, rule, m));
            }
        }
        if mode != Mode::L {
            for &ei in &self.u.outgoing[n] {
                let e = &self.u.edges[ei];
                let rule = if e.unknown.is_some() {
                    Some(("E-UNK", Mode::S))
                } else {
                    forward_rule(e.kind, mode, self.kind(e.from))
                };
                if let Some((rule, m)) = rule {
                    out.push(self.trans(ei, Dir::Forward, e.to, rule, m));
                }
            }
        }
        out
    }

    fn trans(&self, ei: usize, dir: Dir, to: usize, rule: &'static str, mode: Mode) -> Trans {
        let e = &self.u.edges[ei];
        Trans {
            hop: Hop {
                edge: ei,
                dir,
                mode: self.overwrite(to, mode),
                rule,
            },
            to,
            certain_edge: e.unknown.is_none() && e.origin != Origin::Inferred,
        }
    }

    /// Reasons added by following `t` from node `n` (§9 `unknown_reasons`).
    fn trans_reasons(&self, n: usize, t: &Trans) -> Vec<&'static str> {
        let mut r = Vec::new();
        let e = &self.u.edges[t.hop.edge];
        if let Some(x) = e.unknown {
            r.push(x);
        }
        if e.origin == Origin::Inferred {
            r.push("inferred_edge");
        }
        let node = &self.u.nodes[n];
        if let Some(x) = node.unanalyzed {
            r.push(x);
        }
        if node.gap.is_some() {
            r.push("analysis_gap");
        }
        r
    }

    fn entrances(&self) -> (Vec<Entrance>, Vec<Init>, bool) {
        let d = self.diff;
        let u = self.u;
        let mut ents = Vec::new();
        let mut inits = Vec::new();
        let id = |s: &str| u.index[s];
        let push = |ents: &mut Vec<Entrance>, e: Entrance| {
            ents.push(e);
            ents.len() - 1
        };

        // Node entrances, in the order of `diff.nodes` (§4.1, §9).
        for (i, e) in d.nodes.iter().enumerate() {
            let n = id(e.union_id());
            let key = push(&mut ents, Entrance::Node(i));
            if e.class == NodeClass::Unchanged {
                // Location-only change: E-GEN-R only, not an entrance itself.
                if e.facets.contains("relocated") {
                    inits.push(Init {
                        state: (n, Mode::L),
                        path: Path { key, hops: vec![] },
                        certain: true,
                        reasons: BTreeSet::new(),
                    });
                }
                continue;
            }
            if e.seeds.is_empty() {
                continue;
            }
            let node = &u.nodes[n];
            let mut reasons = BTreeSet::new();
            if let Some(r) = node.unanalyzed {
                reasons.insert(r);
            }
            if node.gap.is_some() {
                reasons.insert("analysis_gap");
            }
            if e.class == NodeClass::Unknown && e.facets.contains("fingerprint_unavailable") {
                reasons.insert("fingerprint_unavailable");
            }
            let certain = e.class != NodeClass::Unknown && !node.uncertain();
            inits.push(Init {
                state: (n, Mode::S),
                path: Path { key, hops: vec![] },
                certain,
                reasons,
            });
        }

        // Edge entrances (§3.4), after the node entrances.
        for (i, e) in d.edges.iter().enumerate() {
            let key = push(&mut ents, Entrance::Edge(i));
            let (kind, f, t) = &e.key;
            if f == t {
                continue; // self-loop (§2.2)
            }
            let ei = u.edge_index[&(*kind, id(f), id(t))];
            let ue = &u.edges[ei];
            let unk = ue.unknown.is_some()
                || (e.class == EdgeClass::Changed && e.facets.contains(&"analysis"));
            let mut reasons = BTreeSet::new();
            if let Some(r) = ue.unknown {
                reasons.insert(r);
            }
            let ends: Vec<(usize, Dir, &'static str, Mode)> = if unk {
                vec![
                    (ue.from, Dir::Reverse, "E-UNK", Mode::S),
                    (ue.to, Dir::Forward, "E-UNK", Mode::S),
                ]
            } else {
                let mut v = Vec::new();
                if let Some((r, m)) =
                    reverse_rule(ue.kind, Mode::S, self.kind(ue.to), self.kind(ue.from))
                {
                    v.push((ue.from, Dir::Reverse, r, m));
                }
                if let Some((r, m)) = forward_rule(ue.kind, Mode::S, self.kind(ue.from)) {
                    v.push((ue.to, Dir::Forward, r, m));
                }
                v
            };
            if ue.origin == Origin::Inferred {
                reasons.insert("inferred_edge");
            }
            let certain = !unk && ue.origin != Origin::Inferred;
            for (n, dir, rule, m) in ends {
                inits.push(Init {
                    state: (n, self.overwrite(n, m)),
                    path: Path {
                        key,
                        hops: vec![Hop {
                            edge: ei,
                            dir,
                            mode: self.overwrite(n, m),
                            rule,
                        }],
                    },
                    certain,
                    reasons: reasons.clone(),
                });
            }
        }

        // Gap entrances: G3 (changed gaps), then G2 (nodes inside gaps).
        let gap_ent = |inits: &mut Vec<Init>, n: usize, key: usize| {
            inits.push(Init {
                state: (n, Mode::S),
                path: Path { key, hops: vec![] },
                certain: false,
                reasons: BTreeSet::from(["analysis_gap"]),
            });
        };
        for (g, change) in d
            .gaps_added
            .iter()
            .map(|g| (g, "added"))
            .chain(d.gaps_removed.iter().map(|g| (g, "removed")))
        {
            let scope = d.renames.get(&g.scope).unwrap_or(&g.scope);
            let Some(&n) = u.index.get(scope) else {
                continue;
            };
            let key = push(&mut ents, Entrance::Gap(n, scope.clone(), g.reason, change));
            gap_ent(&mut inits, n, key);
        }
        if d.has_entrance() {
            for (n, node) in u.nodes.iter().enumerate() {
                if let Some((scope, reason)) = &node.gap {
                    let key = push(
                        &mut ents,
                        Entrance::Gap(n, scope.clone(), reason, "present"),
                    );
                    gap_ent(&mut inits, n, key);
                }
            }
        }

        // Configuration change: every node (CF1).
        let config = d.configuration_changed
            || d.nodes
                .iter()
                .any(|e| e.seeds.iter().any(|s| *s == "config" || *s == "toolchain"));
        if config {
            for n in 0..u.nodes.len() {
                let key = push(&mut ents, Entrance::Configuration(n));
                inits.push(Init {
                    state: (n, self.overwrite(n, Mode::S)),
                    path: Path { key, hops: vec![] },
                    certain: false,
                    reasons: BTreeSet::from(["configuration_changed"]),
                });
            }
        }
        (ents, inits, config)
    }

    /// Layered breadth-first search with the deterministic choice of the main
    /// path (§9). `certain` restricts it to phase 1.
    fn bfs(&self, inits: &[Init], certain: bool) -> BTreeMap<State, Path> {
        let mut best: BTreeMap<State, Path> = BTreeMap::new();
        let mut pending: BTreeMap<usize, BTreeMap<State, Path>> = BTreeMap::new();
        let offer = |pending: &mut BTreeMap<usize, BTreeMap<State, Path>>, st: State, p: Path| {
            let layer = pending.entry(p.hops.len()).or_default();
            match layer.get(&st) {
                Some(cur) if cur.cmp_key() <= p.cmp_key() => {}
                _ => {
                    layer.insert(st, p);
                }
            }
        };
        for i in inits.iter().filter(|i| !certain || i.certain) {
            offer(&mut pending, i.state, i.path.clone());
        }
        while let Some((_, layer)) = pending.pop_first() {
            let mut fresh = Vec::new();
            for (st, p) in layer {
                if let std::collections::btree_map::Entry::Vacant(v) = best.entry(st) {
                    v.insert(p);
                    fresh.push(st);
                }
            }
            for st in fresh {
                if certain && self.u.nodes[st.0].uncertain() {
                    continue; // beyond an unanalyzed node is unknown (K-UNK, U4)
                }
                for t in self.successors(st) {
                    if certain && !t.certain_edge {
                        continue;
                    }
                    let target = (t.to, t.hop.mode);
                    if best.contains_key(&target) {
                        continue;
                    }
                    let mut p = best[&st].clone();
                    p.hops.push(t.hop);
                    offer(&mut pending, target, p);
                }
            }
        }
        best
    }
}

/// Run the propagation rules on a semantic diff.
pub fn propagate(diff: &SemanticDiff) -> Propagation {
    let union = Union::build(diff);
    let eng = Engine { diff, u: &union };
    let (entrances, inits, config_expansion) = eng.entrances();
    let certain = eng.bfs(&inits, true);
    let all = eng.bfs(&inits, false);

    // unknown_reasons: union over all paths, as a monotone fixed point.
    let mut reasons: BTreeMap<State, BTreeSet<&'static str>> =
        all.keys().map(|s| (*s, BTreeSet::new())).collect();
    for i in &inits {
        if let Some(r) = reasons.get_mut(&i.state) {
            r.extend(i.reasons.iter().copied());
        }
    }
    let succ: BTreeMap<State, Vec<Trans>> = all.keys().map(|s| (*s, eng.successors(*s))).collect();
    let mut work: BTreeSet<State> = all.keys().copied().collect();
    while let Some(st) = work.pop_first() {
        let from = reasons[&st].clone();
        for t in &succ[&st] {
            let target = (t.to, t.hop.mode);
            let mut add: BTreeSet<&'static str> = from.clone();
            add.extend(eng.trans_reasons(st.0, t));
            let cur = reasons.get_mut(&target).expect("successor is reachable");
            let before = cur.len();
            cur.extend(add);
            if cur.len() != before {
                work.insert(target);
            }
        }
    }
    let mut unknown_edges: BTreeSet<usize> = succ
        .values()
        .flatten()
        .map(|t| t.hop.edge)
        .filter(|e| union.edges[*e].unknown.is_some())
        .collect();
    for i in &inits {
        if let Some(h) = i.path.hops.first()
            && union.edges[h.edge].unknown.is_some()
        {
            unknown_edges.insert(h.edge);
        }
    }

    let diff_entrance: BTreeSet<usize> = diff
        .nodes
        .iter()
        .filter(|e| !e.seeds.is_empty())
        .map(|e| union.index[e.union_id()])
        .collect();
    // Role `changed`: the diff says the node changed (not merely `unknown`).
    let changed: BTreeSet<usize> = diff
        .nodes
        .iter()
        .filter(|e| !e.seeds.is_empty() && e.class != NodeClass::Unknown)
        .map(|e| union.index[e.union_id()])
        .collect();
    let seed_c0: BTreeSet<usize> = inits
        .iter()
        .filter(|i| i.certain && i.path.hops.is_empty() && i.state.1 == Mode::S)
        .map(|i| i.state.0)
        .collect();

    let mut per_node: BTreeMap<usize, Vec<State>> = BTreeMap::new();
    for st in all.keys().filter(|s| s.1 != Mode::L) {
        per_node.entry(st.0).or_default().push(*st);
    }
    let pick = |map: &BTreeMap<State, Path>, states: &[State]| -> Option<Path> {
        states
            .iter()
            .filter_map(|s| map.get(s))
            .min_by(|a, b| a.cmp_key().cmp(&b.cmp_key()))
            .cloned()
    };
    let mut impacted = Vec::new();
    for (n, states) in per_node {
        let node = &union.nodes[n];
        let (class, path) = if seed_c0.contains(&n) {
            (
                Class::Seed,
                pick(&certain, &[(n, Mode::S)]).expect("seed is in phase 1"),
            )
        } else if let Some(p) = pick(&certain, &states) {
            (
                if p.hops.len() <= 1 {
                    Class::Direct
                } else {
                    Class::Transitive
                },
                p,
            )
        } else {
            (Class::Unknown, pick(&all, &states).expect("reachable"))
        };
        let modes: BTreeSet<Mode> = states.iter().map(|s| s.1).collect();
        let mut roles = BTreeSet::new();
        let entrance = diff_entrance.contains(&n);
        let is_changed = changed.contains(&n);
        if is_changed {
            roles.insert("changed");
        }
        match node.kind {
            NodeKind::Test | NodeKind::Proof => {
                roles.insert("revalidate");
            }
            NodeKind::Artifact => {
                roles.insert("regenerate");
            }
            _ => {
                for m in &modes {
                    match m {
                        Mode::S | Mode::A if !is_changed => {
                            roles.insert("affected");
                        }
                        Mode::P | Mode::R => {
                            roles.insert("related");
                        }
                        Mode::B => {
                            roles.insert("build");
                        }
                        Mode::T => {
                            roles.insert("coverage");
                        }
                        _ => {}
                    }
                }
            }
        }
        let mut unknown_reasons = BTreeSet::new();
        for st in &states {
            unknown_reasons.extend(reasons[st].iter().copied());
        }
        impacted.push(Impacted {
            node: n,
            class,
            depth: path.hops.len(),
            modes,
            roles,
            unknown_reasons,
            path,
            diff_entrance: entrance,
        });
    }
    Propagation {
        union,
        entrances,
        impacted,
        unknown_edges,
        config_expansion,
    }
}
