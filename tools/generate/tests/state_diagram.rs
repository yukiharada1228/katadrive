//! Tests of the `state-diagram` generator (Issue E13-02, requirement ID
//! GEN-01). Test names start with the acceptance criterion they support.
//!
//! - ac1: the lighting diagrams contain every row of the E06-01 transition
//!   table (the full edge-set comparison is scripts/generate/compare_state_diagram.py,
//!   run by scripts/generate/check_lighting_diagrams.sh).
//! - ac2: a transition changed in the graph without regenerating makes the
//!   staleness check of generated/lighting fail.
//! - ac3: the fixture with unknown guards and dynamic transitions shows them
//!   as unknown.

mod common;

use common::repo_root;
use kd_generate::generators::state_diagram::{GUARD_UNKNOWN, StateDiagram};
use kd_generate::store::{self, Status};
use kd_generate::{Generator, Inputs, plan};
use kd_graph::{AttrValue, Document, EdgeKind};

const LIGHTING_GRAPH: &str = "testdata/graph/lighting-sample.json";
const LIGHTING_OUT: &str = "generated/lighting";
const TABLE: &str = "docs/requirements/lighting-transitions.csv";
const FIXTURE: &str = "testdata/generate/state-diagram/input/graph.json";
const FIXTURE_OUT: &str = "testdata/generate/state-diagram/expected";

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel)).unwrap()
}

fn bodies(rel_graph: &str, bytes: Vec<u8>) -> Vec<(String, String)> {
    let inputs = Inputs::from_memory(vec![(rel_graph.to_string(), bytes)]).unwrap();
    StateDiagram
        .generate(&inputs)
        .unwrap()
        .into_iter()
        .map(|o| (o.path, String::from_utf8(o.body).unwrap()))
        .collect()
}

fn body_of<'a>(outs: &'a [(String, String)], path: &str) -> &'a str {
    &outs
        .iter()
        .find(|(p, _)| p == path)
        .unwrap_or_else(|| panic!("no output {path}"))
        .1
}

fn fixture_doc() -> Document {
    kd_graph::check_bytes(read(FIXTURE).as_bytes()).unwrap()
}

fn generate_doc(doc: &Document) -> Result<Vec<kd_generate::Output>, String> {
    let inputs = Inputs::from_memory(vec![(FIXTURE.to_string(), doc.to_canonical_bytes())])
        .map_err(|e| e.to_string())?;
    StateDiagram.generate(&inputs)
}

fn assert_up_to_date(out: &str, input: &str) {
    let root = repo_root();
    let inputs = Inputs::load(&root, &[input.to_string()]).unwrap();
    let p = plan(out, &[&StateDiagram], &inputs).unwrap();
    let report = store::check(&root, &p).unwrap();
    assert!(!report.entries.is_empty());
    for e in &report.entries {
        assert_eq!(
            e.status,
            Status::UpToDate,
            "{} is {} ({:?}); regenerate (generated/README.md) and review the diff",
            e.path,
            e.status.as_str(),
            e.detail
        );
    }
}

/// Rows of the transition table: (row_id, state, event, guard, next_state).
/// The table has no quoted fields (checked here), so splitting on commas is
/// exact for these columns.
fn table_rows() -> Vec<[String; 5]> {
    let text = read(TABLE);
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().unwrap().split(',').collect();
    let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
    let idx = [
        col("row_id"),
        col("state"),
        col("event"),
        col("guard"),
        col("next_state"),
    ];
    lines
        .filter(|l| !l.is_empty())
        .map(|l| {
            assert!(!l.contains('"'), "quoted CSV field in {l}");
            let f: Vec<&str> = l.split(',').collect();
            idx.map(|i| f[i].to_string())
        })
        .collect()
}

#[test]
fn ac1_lighting_diagrams_are_up_to_date() {
    assert_up_to_date(LIGHTING_OUT, LIGHTING_GRAPH);
}

#[test]
fn ac1_every_table_row_is_drawn_once_between_its_states() {
    let outs = bodies(LIGHTING_GRAPH, read(LIGHTING_GRAPH).into_bytes());
    let dot = body_of(&outs, "state-diagram/lighting.dot");
    let mmd = body_of(&outs, "state-diagram/lighting.mmd");
    let rows = table_rows();
    assert_eq!(rows.len(), 69, "E06-01 has 69 transitions");
    // State name -> diagram id, read from the DOT node lines.
    let id_of = |name: &str| -> String {
        let needle = format!(" [label=\"{name}\"];");
        let line = dot
            .lines()
            .find(|l| l.ends_with(&needle) && !l.contains("->"))
            .unwrap_or_else(|| panic!("state {name} not drawn"));
        line.trim().split(' ').next().unwrap().to_string()
    };
    for [row, state, event, guard, next] in &rows {
        let label = format!("{row} {event} [{guard}]");
        let edge = format!(
            "    {} -> {} [label=\"{label}\"];",
            id_of(state),
            id_of(next)
        );
        assert_eq!(dot.lines().filter(|l| *l == edge).count(), 1, "DOT: {edge}");
        let arrow = format!("    {} --> {} : ", id_of(state), id_of(next));
        let line = mmd
            .lines()
            .find(|l| l.starts_with(&arrow))
            .unwrap_or_else(|| panic!("Mermaid: no arrow {arrow}"));
        let labels: Vec<&str> = line[arrow.len()..].split("<br/>").collect();
        assert_eq!(
            labels.iter().filter(|l| **l == label).count(),
            1,
            "Mermaid: {label}"
        );
    }
    // Nothing else: one DOT edge per row and no unknown mark.
    assert_eq!(
        dot.lines().filter(|l| l.contains(" -> ")).count(),
        rows.len()
    );
    let arrows = dot
        .lines()
        .filter(|l| l.contains(" -> "))
        .chain(mmd.lines().filter(|l| l.contains(" --> ")));
    for l in arrows {
        assert!(
            !l.contains('?') && !l.contains("dashed"),
            "unexpected unknown: {l}"
        );
    }
    assert!(!dot.contains("unknown_target") && !mmd.contains("unknown_target"));
}

#[test]
fn ac2_transition_changed_in_graph_without_regeneration_is_stale() {
    let root = repo_root();
    let mut doc = kd_graph::check_bytes(read(LIGHTING_GRAPH).as_bytes()).unwrap();
    // T-068: FAULT --RESET [RECOVERY_CONDITION]--> OFF now goes to MANUAL.
    let t = doc
        .nodes
        .iter_mut()
        .find(|n| n.id == "tr:lighting/T-068")
        .unwrap();
    t.attributes
        .insert("next_state".into(), AttrValue::Str("MANUAL".into()));
    for e in doc.edges.iter_mut() {
        if e.from == "tr:lighting/T-068" && e.kind == EdgeKind::TargetState {
            e.to = "variant:kd_lighting_domain::Mode::Manual".into();
        }
    }
    let inputs =
        Inputs::from_memory(vec![(LIGHTING_GRAPH.to_string(), doc.to_canonical_bytes())]).unwrap();
    let p = plan(LIGHTING_OUT, &[&StateDiagram], &inputs).unwrap();
    let report = store::check(&root, &p).unwrap();
    assert!(!report.is_clean());
    for e in &report.entries {
        assert_eq!(e.status, Status::Stale, "{}", e.path);
    }
    let changed = String::from_utf8(
        p.files
            .iter()
            .find(|f| f.path.ends_with("state-diagram/lighting.dot"))
            .unwrap()
            .bytes
            .clone(),
    )
    .unwrap();
    assert!(changed.contains("[label=\"T-068 RESET [RECOVERY_CONDITION]\"]"));
}

#[test]
fn ac3_fixture_matches_golden_output() {
    assert_up_to_date(FIXTURE_OUT, FIXTURE);
}

#[test]
fn ac3_unknown_guard_and_dynamic_transitions_are_shown_as_unknown() {
    let outs = bodies(FIXTURE, read(FIXTURE).into_bytes());
    let dot = body_of(&outs, "state-diagram/door.dot");
    let mmd = body_of(&outs, "state-diagram/door.mmd");
    for body in [dot, mmd] {
        // D-03 declares no guard.
        assert!(
            body.contains(&format!("D-03 UNLOCK [{GUARD_UNKNOWN}]")),
            "{body}"
        );
        // D-06: unknown transition node, no guard, no triggered_by edge.
        assert!(body.contains(&format!(
            "D-06 TIMER [{GUARD_UNKNOWN}], ? transition unknown macro_expansion, \
             ? event unresolved no_edge"
        )));
        // D-04 / D-05: dynamic targets go to the unknown pseudo-state.
        assert!(body.contains("? target unknown generated_code, declared ALARM"));
        assert!(body.contains("? target unknown no_edge, declared LOCKED"));
        assert!(body.contains("\"? unknown target\""));
        // D-01 is fully declared.
        assert!(
            body.contains("D-01 UNLOCK [CODE_OK]\n") || body.contains("D-01 UNLOCK [CODE_OK]\"];")
        );
    }
    assert!(dot.contains("s1 -> unknown_target [label=\"D-04 TAMPER"));
    assert!(dot.contains("s0 -> unknown_target [label=\"D-05 LOCK"));
    assert!(dot.contains("[label=\"D-03 UNLOCK [? guard unknown]\", style=dashed]"));
    assert!(mmd.contains("s1 --> unknown_target : D-04 TAMPER"));
    // The summary keeps the count of rows with unknown parts.
    let sum = body_of(&outs, "state-diagram/door.summary.mmd");
    assert!(sum.contains("s1 --> s1 : UNLOCK (1 row) (? 1 with unknown parts)"));
    // A second machine gets its own files.
    assert!(body_of(&outs, "state-diagram/horn.dot").contains("H-01 SOUND [ALWAYS]"));
}

#[test]
fn removing_the_guard_turns_a_declared_guard_into_unknown() {
    let mut doc = fixture_doc();
    let t = doc
        .nodes
        .iter_mut()
        .find(|n| n.id == "tr:door/D-01")
        .unwrap();
    t.attributes.remove("guard");
    let outs = generate_doc(&doc).unwrap();
    let dot = String::from_utf8(
        outs.iter()
            .find(|o| o.path == "state-diagram/door.dot")
            .unwrap()
            .body
            .clone(),
    )
    .unwrap();
    assert!(dot.contains("D-01 UNLOCK [? guard unknown]"));
}

#[test]
fn inconsistent_state_to_variant_mapping_fails() {
    let mut doc = fixture_doc();
    // D-02 now says its target is UNLOCKED while its edge still points to Locked.
    let t = doc
        .nodes
        .iter_mut()
        .find(|n| n.id == "tr:door/D-02")
        .unwrap();
    t.attributes
        .insert("next_state".into(), AttrValue::Str("UNLOCKED".into()));
    let err = generate_doc(&doc).unwrap_err();
    assert!(err.contains("tr:door/D-02"), "{err}");
}

#[test]
fn unsupported_characters_fail_instead_of_breaking_the_diagram() {
    for bad in ["A B", "A\"B", "A;B", "輝度", "A]B"] {
        let mut doc = fixture_doc();
        let t = doc
            .nodes
            .iter_mut()
            .find(|n| n.id == "tr:door/D-01")
            .unwrap();
        t.attributes
            .insert("guard".into(), AttrValue::Str(bad.into()));
        let err = generate_doc(&doc).unwrap_err();
        assert!(err.contains("guard"), "{bad}: {err}");
    }
}

#[test]
fn graph_without_transitions_fails() {
    let mut doc = fixture_doc();
    doc.nodes.retain(|n| !n.id.starts_with("tr:"));
    doc.edges.retain(|e| !e.from.starts_with("tr:"));
    doc.analysis_gaps.clear();
    let err = generate_doc(&doc).unwrap_err();
    assert!(err.contains("no Transition"), "{err}");
}

#[test]
fn output_does_not_depend_on_node_order_in_memory() {
    let doc = fixture_doc();
    let mut rev = doc.clone();
    rev.nodes.reverse();
    rev.edges.reverse();
    assert_eq!(generate_doc(&doc).unwrap(), generate_doc(&rev).unwrap());
}
