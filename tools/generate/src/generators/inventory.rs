//! `inventory`: framework example generator (E13-01).
//!
//! Not an artifact of GEN-01. It lists what a graph-v0 input contains so that
//! the framework can be tested end to end with one embedded-header output
//! (Markdown) and one sidecar output (CSV):
//!
//! - `inventory/summary.md`: number of nodes per kind and edges per kind;
//! - `inventory/nodes.csv`: `id,kind,origin,analysis` of every node in the
//!   canonical order of the graph.

use std::collections::BTreeMap;

use crate::{Format, Generator, Inputs, Output};

pub struct Inventory;

fn csv_field(v: &str) -> String {
    if v.contains([',', '"', '\n']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v.to_string()
    }
}

impl Generator for Inventory {
    fn name(&self) -> &str {
        "inventory"
    }

    fn version(&self) -> &str {
        "0.1.0"
    }

    fn generate(&self, inputs: &Inputs) -> Result<Vec<Output>, String> {
        let Some((input, doc)) = inputs.graph() else {
            return Err("needs one graph-v0 input".into());
        };
        let mut nodes: BTreeMap<&str, usize> = BTreeMap::new();
        for n in &doc.nodes {
            *nodes.entry(n.kind.as_str()).or_default() += 1;
        }
        let mut edges: BTreeMap<&str, usize> = BTreeMap::new();
        for e in &doc.edges {
            *edges.entry(e.kind.as_str()).or_default() += 1;
        }

        let mut md = String::new();
        md.push_str("# Graph inventory\n\n");
        md.push_str(&format!(
            "Framework example output of kd-generate (E13-01). Graph `{}`, configuration `{}`.\n\n",
            input.path, doc.configuration
        ));
        md.push_str("| Node kind | Count |\n|---|---|\n");
        for (k, c) in &nodes {
            md.push_str(&format!("| {k} | {c} |\n"));
        }
        md.push_str(&format!("| (total) | {} |\n\n", doc.nodes.len()));
        md.push_str("| Edge kind | Count |\n|---|---|\n");
        for (k, c) in &edges {
            md.push_str(&format!("| {k} | {c} |\n"));
        }
        md.push_str(&format!("| (total) | {} |\n", doc.edges.len()));

        let mut csv = String::from("id,kind,origin,analysis\n");
        for n in &doc.nodes {
            let analysis = match n.analysis {
                kd_graph::Analysis::Resolved => "resolved",
                kd_graph::Analysis::Unknown(_) => "unknown",
            };
            csv.push_str(&format!(
                "{},{},{},{}\n",
                csv_field(&n.id),
                n.kind.as_str(),
                n.origin.as_str(),
                analysis
            ));
        }

        Ok(vec![
            Output {
                path: "inventory/summary.md".into(),
                format: Format::Markdown,
                body: md.into_bytes(),
            },
            Output {
                path: "inventory/nodes.csv".into(),
                format: Format::Csv,
                body: csv.into_bytes(),
            },
        ])
    }
}
