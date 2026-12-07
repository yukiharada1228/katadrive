//! `kd-graph`: core of the semantic dependency graph (host tool, Issue E11-03,
//! requirement GRF-01).
//!
//! - Read and write graph-v0 documents (`docs/schemas/graph-v0.schema.json`,
//!   design in `docs/architecture/graph.md`).
//! - Normalize to the canonical order and serialize deterministically: the same
//!   graph content gives the same bytes regardless of the order in which nodes,
//!   edges and keys were produced, the working directory, or the run. The crate
//!   uses ordered collections only (no hash-map iteration), reads no clock and
//!   no environment, and writes no paths of its own.
//! - Check integrity with one error code per kind of defect (graph.md §9).
//! - Provide a reverse index and traversals that keep a visited set and stop on
//!   cyclic graphs (graph.md §6).
//!
//! - Extract build targets, the analysis configuration, types, variants,
//!   fields and functions from `cargo metadata` and a limited `syn` parse
//!   (module [`extract`], Issue E11-07). Extraction from requirement links,
//!   transition metadata and test links is E11-04.

#![forbid(unsafe_code)]

pub mod diag;
pub mod extract;
pub mod ids;
pub mod json;
pub mod model;
pub mod schema;
pub mod sha256;
pub mod traverse;
pub mod validate;

pub use diag::{Diagnostic, ErrorCode};
pub use model::{
    Analysis, AttrValue, Document, Edge, EdgeKind, Evidence, Extractor, Gap, Location, Node,
    NodeKind, Origin, SCHEMA_ID, SCHEMA_VERSION, Supersedes, UnknownReason,
};
pub use traverse::{Direction, GraphIndex};

/// Read a graph-v0 document: strict JSON (`E-PARSE`) and schema rules
/// (`E-SCHEMA`, `E-INVALID-EDGE`). Integrity is not checked; use
/// [`check_bytes`] for the full check.
pub fn read_document(raw: &[u8]) -> Result<Document, Vec<Diagnostic>> {
    read_with_value(raw).map(|(doc, _)| doc)
}

fn read_with_value(raw: &[u8]) -> Result<(Document, json::Value), Vec<Diagnostic>> {
    let value =
        json::parse(raw).map_err(|e| vec![Diagnostic::new(ErrorCode::Parse, "", e.to_string())])?;
    let doc = schema::document_from_value(&value)?;
    Ok((doc, value))
}

/// Full check of a document file as stored (graph.md §9): parse, schema,
/// NFC, integrity, canonical order and canonical bytes. Returns the document
/// when no rule is violated, otherwise every violation found. As in the
/// reference checker, schema violations stop the check before the integrity
/// rules run.
pub fn check_bytes(raw: &[u8]) -> Result<Document, Vec<Diagnostic>> {
    let (doc, value) = read_with_value(raw)?;
    let mut errs = validate::nfc_errors(&value);
    errs.extend(validate::integrity_errors(&doc));
    if raw != json::to_canonical_bytes(&value) {
        errs.push(Diagnostic::new(
            ErrorCode::NonCanonical,
            "",
            "bytes differ from the canonical serialization (graph.md §8)",
        ));
    }
    if errs.is_empty() { Ok(doc) } else { Err(errs) }
}

/// Integrity check of an in-memory document (e.g. built by an extractor)
/// after normalization: everything [`check_bytes`] checks on the canonical
/// bytes of the document.
pub fn check_document(doc: &Document) -> Result<(), Vec<Diagnostic>> {
    check_bytes(&doc.to_canonical_bytes()).map(|_| ())
}

/// Canonical bytes of a graph given in any order or formatting: read, normalize,
/// serialize, then check the result. Fails without output if the input is not a
/// valid graph (the normalized form must pass [`check_bytes`]).
pub fn normalize_bytes(raw: &[u8]) -> Result<Vec<u8>, Vec<Diagnostic>> {
    let doc = read_document(raw)?;
    let out = doc.to_canonical_bytes();
    check_bytes(&out)?;
    Ok(out)
}

/// Graph content hash: SHA-256 of the canonical bytes as 64 lowercase hex
/// digits without prefix (graph.md §8; same notation as evidence-v0
/// `links[].graph_sha256`).
pub fn graph_digest(canonical: &[u8]) -> String {
    sha256::hex_digest(canonical)
}

/// Node fingerprint `sha256:<hex>` over the given fingerprint input (graph.md §5.2).
pub fn fingerprint(input: &[u8]) -> String {
    format!("sha256:{}", sha256::hex_digest(input))
}

/// Fingerprint of a requirement statement: SHA-256 of its NFC UTF-8 bytes,
/// equal to `"sha256:" + statement_sha256` of the requirement registry.
pub fn requirement_fingerprint(statement: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let nfc: String = statement.nfc().collect();
    fingerprint(nfc.as_bytes())
}
