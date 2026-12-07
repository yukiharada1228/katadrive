//! Throwaway SCIP index dumper for the E11-02 spike.
//!
//! Reads an `index.scip` written by `rust-analyzer scip` and prints a sorted
//! JSON summary with the absolute project root replaced by `<root>`.

use protobuf::Message;
use serde_json::{Value, json};

fn roles(bits: i32) -> Vec<&'static str> {
    let table = [
        (1, "Definition"),
        (2, "Import"),
        (4, "WriteAccess"),
        (8, "ReadAccess"),
        (16, "Generated"),
        (32, "Test"),
        (64, "ForwardDefinition"),
    ];
    table
        .iter()
        .filter(|(b, _)| bits & b != 0)
        .map(|(_, n)| *n)
        .collect()
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: scip-probe <index.scip>");
    let bytes = std::fs::read(&path).expect("read index");
    let index = scip::types::Index::parse_from_bytes(&bytes).expect("decode SCIP");

    let meta = index.metadata.as_ref();
    let tool = meta.and_then(|m| m.tool_info.as_ref());
    let mut docs: Vec<Value> = index
        .documents
        .iter()
        .map(|d| {
            let mut symbols: Vec<Value> = d
                .symbols
                .iter()
                .map(|s| {
                    let rels: Vec<Value> = s
                        .relationships
                        .iter()
                        .map(|r| {
                            json!({
                                "symbol": r.symbol,
                                "is_implementation": r.is_implementation,
                                "is_reference": r.is_reference,
                                "is_type_definition": r.is_type_definition,
                                "is_definition": r.is_definition,
                            })
                        })
                        .collect();
                    json!({
                        "symbol": s.symbol,
                        "kind": format!("{:?}", s.kind.enum_value_or_default()),
                        "display_name": s.display_name,
                        "relationships": rels,
                    })
                })
                .collect();
            symbols.sort_by(|a, b| a["symbol"].to_string().cmp(&b["symbol"].to_string()));
            let mut occ: Vec<Value> = d
                .occurrences
                .iter()
                .map(|o| {
                    json!({
                        "range": o.range,
                        "symbol": o.symbol,
                        "roles": roles(o.symbol_roles),
                        "enclosing_range": o.enclosing_range,
                    })
                })
                .collect();
            occ.sort_by_key(|a| a.to_string());
            json!({
                "relative_path": d.relative_path,
                "language": d.language,
                "symbols": symbols,
                "occurrences": occ,
            })
        })
        .collect();
    docs.sort_by(|a, b| {
        a["relative_path"]
            .to_string()
            .cmp(&b["relative_path"].to_string())
    });

    let root = meta.map(|m| m.project_root.clone()).unwrap_or_default();
    let out = json!({
        "tool": tool.map(|t| format!("{} {}", t.name, t.version)),
        "project_root": if root.is_empty() { "" } else { "<root>" },
        "documents": docs,
        "external_symbols": index.external_symbols.len(),
    });
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
