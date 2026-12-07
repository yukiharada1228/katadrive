//! `state-diagram`: state transition diagrams (Mermaid and DOT) generated from
//! the Transition nodes of a graph-v0 input (Issue E13-02, requirement ID
//! GEN-01).
//!
//! Design and rules: docs/architecture/state-diagram.md. In short:
//!
//! - One set of files per state machine (`machine` attribute of the
//!   Transition nodes): `state-diagram/<machine>.mmd` and `.dot` draw one arrow
//!   per transition (row id, event, guard); `<machine>.summary.mmd` and
//!   `.summary.dot` draw one arrow per (source, target) pair with the events
//!   (granularity option for large machines).
//! - States are the `state` / `next_state` attributes. The `source_state`,
//!   `target_state` and `triggered_by` edges decide whether the source, the
//!   target and the event are resolved; they must map each state name to one
//!   Variant (and back), otherwise the generator fails.
//! - Nothing unknown is drawn as known (spec §18.1): a transition without a
//!   `guard` attribute shows `[? guard unknown]`; a transition without exactly
//!   one resolved `target_state` edge (dynamic transition) points to the
//!   pseudo-state `? unknown target`; an unknown Transition node, an
//!   unresolved source or event are marked in the label. Unknown arrows are
//!   dashed in DOT; the pseudo-state is dashed in both.
//! - Values are limited to `A-Z a-z 0-9 _ . -` so that they need no escaping
//!   in either language; other characters make the generator fail.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use kd_graph::{Analysis, AttrValue, Document, Edge, EdgeKind, Node, NodeKind};

use crate::{Format, Generator, Inputs, Output};

pub struct StateDiagram;

/// Output directory (below the generator output directory).
pub const DIR: &str = "state-diagram";

/// Mermaid / DOT id of the pseudo-state for unknown targets.
const UNKNOWN_TARGET_ID: &str = "unknown_target";
const UNKNOWN_TARGET_LABEL: &str = "? unknown target";
/// Line break between the labels of parallel arrows in Mermaid.
pub const MERMAID_BREAK: &str = "<br/>";
/// Label shown for a transition without a declared guard.
pub const GUARD_UNKNOWN: &str = "? guard unknown";

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Target {
    State(String),
    /// Dynamic or unresolved target; the reason and the declared next state.
    Unknown {
        reason: String,
        declared: String,
    },
}

#[derive(Debug, Clone)]
struct Transition {
    row: String,
    source: String,
    event: String,
    guard: Option<String>,
    target: Target,
    /// Unknown parts other than the guard and the target, e.g.
    /// `transition unknown: macro_expansion`.
    marks: Vec<String>,
}

impl Transition {
    fn has_unknown(&self) -> bool {
        self.guard.is_none()
            || matches!(self.target, Target::Unknown { .. })
            || !self.marks.is_empty()
    }

    fn label(&self) -> String {
        let guard = self.guard.as_deref().unwrap_or(GUARD_UNKNOWN);
        let mut notes: Vec<String> = self.marks.clone();
        if let Target::Unknown { reason, declared } = &self.target {
            notes.push(format!("? target unknown {reason}, declared {declared}"));
        }
        let mut s = format!("{} {} [{}]", self.row, self.event, guard);
        for n in notes {
            s.push_str(", ");
            s.push_str(&n);
        }
        s
    }
}

fn is_value(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.' || b == b'-')
}

fn str_attr<'a>(n: &'a Node, key: &str) -> Result<Option<&'a str>, String> {
    match n.attributes.get(key) {
        None => Ok(None),
        Some(AttrValue::Str(s)) => {
            if is_value(s) {
                Ok(Some(s))
            } else {
                Err(format!(
                    "{}: attribute {key} {s:?} has a character outside A-Z a-z 0-9 _ . - \
                     (not supported by the diagram writers)",
                    n.id
                ))
            }
        }
        Some(_) => Err(format!("{}: attribute {key} is not a string", n.id)),
    }
}

fn required(n: &Node, key: &str) -> Result<String, String> {
    str_attr(n, key)?
        .map(str::to_string)
        .ok_or_else(|| format!("{}: missing attribute {key}", n.id))
}

fn reason_of(a: &Analysis) -> &'static str {
    match a {
        Analysis::Resolved => "resolved",
        Analysis::Unknown(r) => r.as_str(),
    }
}

/// Outcome of looking up one edge kind from a transition.
enum Lookup<'a> {
    Resolved(&'a str),
    Unresolved(String),
}

fn lookup<'a>(edges: &[&'a Edge], kind: EdgeKind) -> Lookup<'a> {
    let of_kind: Vec<&&Edge> = edges.iter().filter(|e| e.kind == kind).collect();
    let resolved: Vec<&&Edge> = of_kind
        .iter()
        .copied()
        .filter(|e| e.analysis == Analysis::Resolved)
        .collect();
    match resolved.len() {
        1 => Lookup::Resolved(resolved[0].to.as_str()),
        0 if of_kind.is_empty() => Lookup::Unresolved("no_edge".into()),
        0 => {
            let mut reasons: Vec<&str> = of_kind.iter().map(|e| reason_of(&e.analysis)).collect();
            reasons.sort_unstable();
            reasons.dedup();
            Lookup::Unresolved(reasons.join("+"))
        }
        _ => Lookup::Unresolved("ambiguous".into()),
    }
}

/// Record `name -> variant` for one machine; both directions must be unique.
fn bind(
    names: &mut BTreeMap<String, String>,
    variants: &mut BTreeMap<String, String>,
    what: &str,
    name: &str,
    variant: &str,
    tr: &str,
) -> Result<(), String> {
    match names.entry(name.to_string()) {
        Entry::Vacant(v) => {
            v.insert(variant.to_string());
        }
        Entry::Occupied(o) if o.get() != variant => {
            return Err(format!(
                "{tr}: {what} {name} maps to {variant}, but another transition maps it to {}",
                o.get()
            ));
        }
        Entry::Occupied(_) => {}
    }
    match variants.entry(variant.to_string()) {
        Entry::Vacant(v) => {
            v.insert(name.to_string());
        }
        Entry::Occupied(o) if o.get() != name => {
            return Err(format!(
                "{tr}: {variant} is the {what} {name}, but another transition names it {}",
                o.get()
            ));
        }
        Entry::Occupied(_) => {}
    }
    Ok(())
}

/// Transitions per machine, in the canonical node order of the graph.
fn collect(doc: &Document) -> Result<BTreeMap<String, Vec<Transition>>, String> {
    let mut out_edges: BTreeMap<&str, Vec<&Edge>> = BTreeMap::new();
    for e in &doc.edges {
        if matches!(
            e.kind,
            EdgeKind::SourceState | EdgeKind::TargetState | EdgeKind::TriggeredBy
        ) {
            out_edges.entry(e.from.as_str()).or_default().push(e);
        }
    }
    let mut machines: BTreeMap<String, Vec<Transition>> = BTreeMap::new();
    // Per machine: state name <-> variant, event name <-> variant.
    let mut state_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut state_variants: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut event_names: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();
    let mut event_variants: BTreeMap<String, BTreeMap<String, String>> = BTreeMap::new();

    let mut nodes: Vec<&Node> = doc
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Transition)
        .collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    for n in nodes {
        let machine = required(n, "machine")?;
        let source = required(n, "state")?;
        let event = required(n, "event")?;
        let next = required(n, "next_state")?;
        let guard = str_attr(n, "guard")?.map(str::to_string);
        let row = match str_attr(n, "row_id")? {
            Some(r) => r.to_string(),
            None => {
                let key = n.id.rsplit('/').next().unwrap_or(&n.id);
                if !is_value(key) {
                    return Err(format!(
                        "{}: no row_id and the id key has unsupported characters",
                        n.id
                    ));
                }
                key.to_string()
            }
        };
        let edges = out_edges
            .get(n.id.as_str())
            .map(Vec::as_slice)
            .unwrap_or(&[]);
        let mut marks = Vec::new();
        if let Analysis::Unknown(r) = &n.analysis {
            marks.push(format!("? transition unknown {}", r.as_str()));
        }
        let sn = state_names.entry(machine.clone()).or_default();
        let sv = state_variants.entry(machine.clone()).or_default();
        match lookup(edges, EdgeKind::SourceState) {
            Lookup::Resolved(v) => bind(sn, sv, "state", &source, v, &n.id)?,
            Lookup::Unresolved(r) => marks.push(format!("? source unresolved {r}")),
        }
        let target = match lookup(edges, EdgeKind::TargetState) {
            Lookup::Resolved(v) => {
                bind(sn, sv, "state", &next, v, &n.id)?;
                Target::State(next)
            }
            Lookup::Unresolved(reason) => Target::Unknown {
                reason,
                declared: next,
            },
        };
        let en = event_names.entry(machine.clone()).or_default();
        let evv = event_variants.entry(machine.clone()).or_default();
        match lookup(edges, EdgeKind::TriggeredBy) {
            Lookup::Resolved(v) => bind(en, evv, "event", &event, v, &n.id)?,
            Lookup::Unresolved(r) => marks.push(format!("? event unresolved {r}")),
        }
        if !machine
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        {
            return Err(format!(
                "{}: machine name {machine:?} cannot be used as a file name",
                n.id
            ));
        }
        machines.entry(machine).or_default().push(Transition {
            row,
            source,
            event,
            guard,
            target,
            marks,
        });
    }
    for (m, trs) in &machines {
        let mut rows: Vec<&str> = trs.iter().map(|t| t.row.as_str()).collect();
        rows.sort_unstable();
        if let Some(w) = rows.windows(2).find(|w| w[0] == w[1]) {
            return Err(format!("machine {m}: row id {} is used twice", w[0]));
        }
    }
    Ok(machines)
}

/// State names (sorted) and their diagram ids `s0`, `s1`, ...
fn state_ids(trs: &[Transition]) -> BTreeMap<String, String> {
    let mut names: Vec<&str> = Vec::new();
    for t in trs {
        names.push(&t.source);
        if let Target::State(s) = &t.target {
            names.push(s);
        }
    }
    names.sort_unstable();
    names.dedup();
    names
        .into_iter()
        .enumerate()
        .map(|(i, n)| (n.to_string(), format!("s{i}")))
        .collect()
}

fn target_id<'a>(ids: &'a BTreeMap<String, String>, t: &Target) -> &'a str {
    match t {
        Target::State(s) => &ids[s],
        Target::Unknown { .. } => UNKNOWN_TARGET_ID,
    }
}

/// One arrow of a diagram.
struct Arrow {
    from: String,
    to: String,
    label: String,
    unknown: bool,
}

fn detailed(trs: &[Transition], ids: &BTreeMap<String, String>) -> Vec<Arrow> {
    trs.iter()
        .map(|t| Arrow {
            from: ids[&t.source].clone(),
            to: target_id(ids, &t.target).to_string(),
            label: t.label(),
            unknown: t.has_unknown(),
        })
        .collect()
}

fn summary(trs: &[Transition], ids: &BTreeMap<String, String>) -> Vec<Arrow> {
    // (from id, to id) -> (events, rows, rows with an unknown part)
    let mut groups: BTreeMap<(String, String), (Vec<&str>, usize, usize)> = BTreeMap::new();
    for t in trs {
        let key = (
            ids[&t.source].clone(),
            target_id(ids, &t.target).to_string(),
        );
        let g = groups.entry(key).or_default();
        g.0.push(&t.event);
        g.1 += 1;
        if t.has_unknown() {
            g.2 += 1;
        }
    }
    groups
        .into_iter()
        .map(|((from, to), (mut events, rows, unknown))| {
            events.sort_unstable();
            events.dedup();
            let mut label = format!(
                "{} ({} {})",
                events.join(" "),
                rows,
                if rows == 1 { "row" } else { "rows" }
            );
            if unknown > 0 {
                label.push_str(&format!(" (? {unknown} with unknown parts)"));
            }
            Arrow {
                from,
                to,
                label,
                unknown: unknown > 0,
            }
        })
        .collect()
}

fn has_unknown_target(trs: &[Transition]) -> bool {
    trs.iter()
        .any(|t| matches!(t.target, Target::Unknown { .. }))
}

fn legend(machine: &str, granularity: &str, trs: &[Transition]) -> Vec<String> {
    let unknown = trs.iter().filter(|t| t.has_unknown()).count();
    vec![
        format!(
            "State machine {machine}: {} transitions, {unknown} with unknown parts ({granularity}).",
            trs.len()
        ),
        if granularity.starts_with("summary") {
            "Legend: label = events (number of rows); '?' marks rows the graph does not fully resolve.".into()
        } else {
            "Legend: label = row event [guard]; '?' marks what the graph does not resolve; dashed = unknown.".into()
        },
        "'? guard unknown' = no guard declared; '? unknown target' = no single resolved target_state edge (dynamic).".into(),
        "Layout is left to the renderer. Design: docs/architecture/state-diagram.md (E13-02).".into(),
    ]
}

fn mermaid(
    machine: &str,
    granularity: &str,
    trs: &[Transition],
    ids: &BTreeMap<String, String>,
    arrows: &[Arrow],
) -> String {
    let mut s = String::from("stateDiagram-v2\n");
    for l in legend(machine, granularity, trs) {
        s.push_str(&format!("    %% {l}\n"));
    }
    for (name, id) in ids {
        s.push_str(&format!("    state \"{name}\" as {id}\n"));
    }
    if has_unknown_target(trs) {
        s.push_str(&format!(
            "    state \"{UNKNOWN_TARGET_LABEL}\" as {UNKNOWN_TARGET_ID}\n"
        ));
    }
    s.push_str(
        "    %% Mermaid draws one arrow per pair of states (it keeps only one label of parallel \
         arrows), so the labels of one pair are joined with <br/>.\n",
    );
    // (from, to) -> labels in row order.
    let mut pairs: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for a in arrows {
        pairs
            .entry((a.from.as_str(), a.to.as_str()))
            .or_default()
            .push(&a.label);
    }
    for ((from, to), labels) in pairs {
        s.push_str(&format!(
            "    {from} --> {to} : {}\n",
            labels.join(MERMAID_BREAK)
        ));
    }
    if has_unknown_target(trs) {
        s.push_str("    classDef unknown stroke-dasharray: 5 5\n");
        s.push_str(&format!("    class {UNKNOWN_TARGET_ID} unknown\n"));
    }
    s
}

fn dot(
    machine: &str,
    granularity: &str,
    trs: &[Transition],
    ids: &BTreeMap<String, String>,
    arrows: &[Arrow],
) -> String {
    let mut s = format!("digraph \"{machine}\" {{\n");
    for l in legend(machine, granularity, trs) {
        s.push_str(&format!("    // {l}\n"));
    }
    s.push_str("    node [shape=box, style=rounded];\n");
    for (name, id) in ids {
        s.push_str(&format!("    {id} [label=\"{name}\"];\n"));
    }
    if has_unknown_target(trs) {
        s.push_str(&format!(
            "    {UNKNOWN_TARGET_ID} [label=\"{UNKNOWN_TARGET_LABEL}\", style=dashed];\n"
        ));
    }
    for a in arrows {
        let style = if a.unknown { ", style=dashed" } else { "" };
        s.push_str(&format!(
            "    {} -> {} [label=\"{}\"{style}];\n",
            a.from, a.to, a.label
        ));
    }
    s.push_str("}\n");
    s
}

impl Generator for StateDiagram {
    fn name(&self) -> &str {
        "state-diagram"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn generate(&self, inputs: &Inputs) -> Result<Vec<Output>, String> {
        let Some((_, doc)) = inputs.graph() else {
            return Err("needs one graph-v0 input".into());
        };
        let machines = collect(doc)?;
        if machines.is_empty() {
            return Err("the graph has no Transition node".into());
        }
        let mut outs = Vec::new();
        for (m, trs) in &machines {
            let ids = state_ids(trs);
            let full = detailed(trs, &ids);
            let sum = summary(trs, &ids);
            for (suffix, gran, arrows) in [
                ("", "detailed: every transition row", &full),
                (".summary", "summary: one arrow per source and target", &sum),
            ] {
                outs.push(Output {
                    path: format!("{DIR}/{m}{suffix}.mmd"),
                    format: Format::Mermaid,
                    body: mermaid(m, gran, trs, &ids, arrows).into_bytes(),
                });
                outs.push(Output {
                    path: format!("{DIR}/{m}{suffix}.dot"),
                    format: Format::Dot,
                    body: dot(m, gran, trs, &ids, arrows).into_bytes(),
                });
            }
        }
        Ok(outs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_charset() {
        assert!(is_value("T-068"));
        assert!(is_value("RECOVERY_CONDITION"));
        assert!(!is_value(""));
        assert!(!is_value("a b"));
        assert!(!is_value("a\"b"));
        assert!(!is_value("a;b"));
        assert!(!is_value("輝度"));
    }

    #[test]
    fn label_marks_unknown_parts() {
        let t = Transition {
            row: "D-03".into(),
            source: "LOCKED".into(),
            event: "UNLOCK".into(),
            guard: None,
            target: Target::Unknown {
                reason: "no_edge".into(),
                declared: "LOCKED".into(),
            },
            marks: vec![],
        };
        assert_eq!(
            t.label(),
            "D-03 UNLOCK [? guard unknown], ? target unknown no_edge, declared LOCKED"
        );
        assert!(t.has_unknown());
    }
}
