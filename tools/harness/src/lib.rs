//! kd-harness: language-independent test harness and scenario runner
//! (Issue E05-01; requirement IDs EXP-01, VFY-01, LGT-006).
//!
//! The harness reads the golden oracle (testdata/golden, E06-02), drives an
//! implementation through an adapter process speaking the line protocol
//! `KDH/1` on standard input/output, compares every reported field with the
//! oracle and writes a machine-readable JSON report. See
//! docs/development/harness.md for the adapter contract and the report format.
//!
//! The harness never derives expectations itself and never changes the oracle.
#![forbid(unsafe_code)]

pub mod cli;
pub mod golden;
pub mod json;
pub mod protocol;
pub mod runner;
pub mod sha256;
