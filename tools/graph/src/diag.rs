//! Diagnostics with the error codes of `docs/architecture/graph.md` §9.

use std::fmt;

/// Error codes. Each kind of defect has its own code so that a duplicate ID, a
/// dangling reference and an invalid edge are reported as different errors
/// (E11-03 acceptance criterion).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ErrorCode {
    /// Not readable as JSON, duplicate key, floating point number, BOM.
    Parse,
    /// Schema violation outside `edges` (required keys, kind/prefix, ID patterns, paths, version).
    Schema,
    /// Schema violation of an edge (unknown kind, endpoints, origin, evidence, unknown_reason).
    InvalidEdge,
    /// Duplicate node ID.
    DupNode,
    /// Duplicate edge `(kind, from, to)`.
    DupEdge,
    /// Reference to a node that does not exist.
    Dangling,
    /// Edge or gap configuration differs from the document configuration.
    Config,
    /// Undeclared or duplicate extractor.
    Extractor,
    /// Self-loop on an edge kind other than `depends_on`.
    SelfLoop,
    /// Cycle in `contains`/`refines`, or a `contains` child with two parents.
    Structure,
    /// `analysis = unknown` node not covered by `analysis_gaps`.
    Gap,
    /// Invalid `supersedes` information.
    Supersedes,
    /// Arrays not in canonical order.
    Order,
    /// Bytes differ from the canonical serialization.
    NonCanonical,
    /// String not in Unicode NFC.
    Nfc,
}

impl ErrorCode {
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::Parse => "E-PARSE",
            ErrorCode::Schema => "E-SCHEMA",
            ErrorCode::InvalidEdge => "E-INVALID-EDGE",
            ErrorCode::DupNode => "E-DUP-NODE",
            ErrorCode::DupEdge => "E-DUP-EDGE",
            ErrorCode::Dangling => "E-DANGLING",
            ErrorCode::Config => "E-CONFIG",
            ErrorCode::Extractor => "E-EXTRACTOR",
            ErrorCode::SelfLoop => "E-SELF-LOOP",
            ErrorCode::Structure => "E-STRUCTURE",
            ErrorCode::Gap => "E-GAP",
            ErrorCode::Supersedes => "E-SUPERSEDES",
            ErrorCode::Order => "E-ORDER",
            ErrorCode::NonCanonical => "E-NONCANONICAL",
            ErrorCode::Nfc => "E-NFC",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One finding: code, JSON-pointer-like location inside the document, message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: ErrorCode,
    /// Location in the document, e.g. `/edges/3/to`. Empty for the whole document.
    pub path: String,
    pub message: String,
}

impl Diagnostic {
    pub fn new(code: ErrorCode, path: impl Into<String>, message: impl Into<String>) -> Self {
        Diagnostic {
            code,
            path: path.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.path.is_empty() {
            write!(f, "{}: {}", self.code, self.message)
        } else {
            write!(f, "{}: {}: {}", self.code, self.path, self.message)
        }
    }
}
