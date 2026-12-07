//! `kd-generate`: generator framework shared by every artifact generator
//! (host tool, Issue E13-01, requirement IDs GEN-01 and EVD-01).
//!
//! The framework, not the individual generators, owns:
//!
//! - **Inputs** ([`Inputs`]): files read relative to an explicit workspace
//!   root, hashed with SHA-256, IR-family documents recognised by their
//!   `schema`/`schema_version`; a graph-v0 input must pass the full check of
//!   the IR core (`kd_graph::check_bytes`).
//! - **Planning** ([`plan`]): runs the generators (pure functions of the
//!   inputs) and attaches the provenance header ([`provenance`]) to every
//!   output. The result is sorted and contains no time, no absolute path and no
//!   environment value, so the same inputs give the same bytes (GEN-01).
//! - **Dedicated output directory** ([`store`]): files without a valid header
//!   are hand-written and are never overwritten or deleted; generated files
//!   whose body was edited by hand are not overwritten either.
//! - **Staleness check** ([`store::check`]): compares the plan with the
//!   output directory without writing anything.
//! - **Evidence** ([`evidence`]): builds an evidence-v0 record of a run.
//!
//! The individual artifact generators (state diagram, dependency graph,
//! requirement table, reports) are out of scope (E13-02 and later). The
//! [`generators::inventory`] generator only exercises the framework.
//!
//! Design: docs/architecture/generation.md.

#![forbid(unsafe_code)]

pub mod evidence;
pub mod generators;
pub mod path;
pub mod provenance;
pub mod store;
pub mod time;

use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

use kd_graph::json::Value;
pub use provenance::{Format, InputRef, Provenance};

/// Version of the framework written to every header (`framework:` line).
pub const FRAMEWORK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// SHA-256 as 64 lowercase hex digits.
pub fn sha256_hex(data: &[u8]) -> String {
    kd_graph::sha256::hex_digest(data)
}

/// Errors of the framework. [`Error::exit_code`] maps them to the exit codes
/// of the CLI contract (docs/cli/contract.md §3.4, §5).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// Invalid arguments or inputs (exit code 2).
    Input(String),
    /// A generator failed or produced an invalid output (exit code 2).
    Generator { generator: String, message: String },
    /// Writing would overwrite or delete a file that is not an unmodified
    /// generated file (exit code 2, `write.refused_overwrite`).
    RefusedOverwrite { path: String, reason: String },
    /// I/O failure while reading the output directory or writing (exit code 5).
    Io { path: String, message: String },
}

impl Error {
    pub fn exit_code(&self) -> u8 {
        match self {
            Error::Input(_) | Error::Generator { .. } | Error::RefusedOverwrite { .. } => 2,
            Error::Io { .. } => 5,
        }
    }

    /// Diagnostic code (docs/cli/contract.md §6.5 style).
    pub fn code(&self) -> &'static str {
        match self {
            Error::Input(_) => "input.invalid",
            Error::Generator { .. } => "generate.generator_failed",
            Error::RefusedOverwrite { .. } => "write.refused_overwrite",
            Error::Io { .. } => "write.failed",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Input(m) => write!(f, "{m}"),
            Error::Generator { generator, message } => {
                write!(f, "generator {generator}: {message}")
            }
            Error::RefusedOverwrite { path, reason } => {
                write!(f, "{path}: refused to overwrite or delete: {reason}")
            }
            Error::Io { path, message } => write!(f, "{path}: {message}"),
        }
    }
}

impl std::error::Error for Error {}

/// One loaded input file.
#[derive(Debug, Clone)]
pub struct InputFile {
    /// Path relative to the workspace root.
    pub path: String,
    pub bytes: Vec<u8>,
    pub sha256: String,
    pub schema: Option<String>,
    pub schema_version: Option<String>,
}

impl InputFile {
    pub fn to_ref(&self) -> InputRef {
        InputRef {
            path: self.path.clone(),
            sha256: self.sha256.clone(),
            schema: self.schema.clone(),
            schema_version: self.schema_version.clone(),
        }
    }
}

/// The inputs of one run, sorted by path.
#[derive(Debug, Clone)]
pub struct Inputs {
    files: Vec<InputFile>,
    graph: Option<(usize, kd_graph::Document)>,
}

fn top_level_str(v: &Value, key: &str) -> Option<String> {
    match v {
        Value::Object(m) => match m.get(key) {
            Some(Value::Str(s)) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    }
}

impl Inputs {
    /// Read the given root-relative paths below `root`.
    pub fn load(root: &Path, paths: &[String]) -> Result<Inputs, Error> {
        let mut files = Vec::new();
        for p in paths {
            path::check(p).map_err(|e| Error::Input(format!("input {p:?}: {e}")))?;
            let bytes = std::fs::read(path::join(root, p))
                .map_err(|e| Error::Input(format!("input {p}: cannot read: {}", e.kind())))?;
            files.push((p.clone(), bytes));
        }
        Self::from_memory(files)
    }

    /// Build the inputs from `(root-relative path, bytes)` pairs.
    pub fn from_memory(files: Vec<(String, Vec<u8>)>) -> Result<Inputs, Error> {
        let mut loaded: Vec<InputFile> = Vec::new();
        for (p, bytes) in files {
            path::check(&p).map_err(|e| Error::Input(format!("input {p:?}: {e}")))?;
            let (schema, schema_version) = match kd_graph::json::parse(&bytes) {
                Ok(v) => (
                    top_level_str(&v, "schema"),
                    top_level_str(&v, "schema_version"),
                ),
                Err(_) => (None, None),
            };
            for (what, v) in [("schema", &schema), ("schema_version", &schema_version)] {
                if let Some(s) = v
                    && !provenance::is_token(s)
                {
                    return Err(Error::Input(format!(
                        "input {p}: {what} {s:?} cannot be recorded"
                    )));
                }
            }
            loaded.push(InputFile {
                sha256: sha256_hex(&bytes),
                path: p,
                bytes,
                schema,
                schema_version,
            });
        }
        loaded.sort_by(|a, b| a.path.cmp(&b.path));
        if let Some(w) = loaded.windows(2).find(|w| w[0].path == w[1].path) {
            return Err(Error::Input(format!("input {} given twice", w[0].path)));
        }
        let mut graph = None;
        for (i, f) in loaded.iter().enumerate() {
            if f.schema.as_deref() != Some(kd_graph::SCHEMA_ID) {
                continue;
            }
            if graph.is_some() {
                return Err(Error::Input(
                    "more than one graph-v0 input (the configuration would be ambiguous)".into(),
                ));
            }
            let doc = kd_graph::check_bytes(&f.bytes).map_err(|errs| {
                let first = errs.first().map(|d| d.to_string()).unwrap_or_default();
                Error::Input(format!(
                    "input {}: not a valid canonical graph-v0 document ({} problem(s), first: {first})",
                    f.path,
                    errs.len()
                ))
            })?;
            graph = Some((i, doc));
        }
        Ok(Inputs {
            files: loaded,
            graph,
        })
    }

    /// All inputs, sorted by path.
    pub fn files(&self) -> &[InputFile] {
        &self.files
    }

    /// The graph-v0 input, if any, with its parsed document.
    pub fn graph(&self) -> Option<(&InputFile, &kd_graph::Document)> {
        self.graph.as_ref().map(|(i, d)| (&self.files[*i], d))
    }

    /// Configuration id of the run: the `configuration` of the graph input
    /// (ADR-0007 decision 2(e): generate takes the configuration from the graph).
    pub fn configuration(&self) -> Option<&str> {
        self.graph.as_ref().map(|(_, d)| d.configuration.as_str())
    }

    pub fn refs(&self) -> Vec<InputRef> {
        self.files.iter().map(InputFile::to_ref).collect()
    }
}

/// One output of a generator, before the header is attached.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Output {
    /// Path relative to the output directory.
    pub path: String,
    pub format: Format,
    pub body: Vec<u8>,
}

/// A generator: a pure function from the inputs to outputs.
///
/// Contract (checked where possible, otherwise by the golden tests of each
/// generator; docs/architecture/generation.md §6):
/// - no clock, environment variable, current directory, random number or
///   hash-map iteration order may influence the output;
/// - outputs are text in the declared [`Format`]; the framework adds the header;
/// - `version` changes whenever the output for the same inputs changes.
pub trait Generator {
    /// Name, `[a-z0-9-]+` (also the `--generator` argument).
    fn name(&self) -> &str;
    /// Version of the generator logic (semantic version).
    fn version(&self) -> &str;
    fn generate(&self, inputs: &Inputs) -> Result<Vec<Output>, String>;
}

/// One file the run should produce.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedFile {
    /// Path relative to the output directory.
    pub path: String,
    pub generator: String,
    /// Complete file content (header and body, or sidecar text).
    pub bytes: Vec<u8>,
}

/// The complete, deterministic result of running the generators.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    /// Output directory relative to the workspace root.
    pub out_dir: String,
    /// Sorted by path.
    pub files: Vec<PlannedFile>,
    /// Names (and versions) of the generators that ran.
    pub generators: Vec<(String, String)>,
    pub inputs: Vec<InputRef>,
    pub configuration: Option<String>,
}

impl Plan {
    pub fn generator_names(&self) -> BTreeSet<&str> {
        self.generators.iter().map(|(n, _)| n.as_str()).collect()
    }
}

fn is_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Check the output directory argument.
pub fn check_out_dir(out_dir: &str) -> Result<(), Error> {
    path::check(out_dir).map_err(|e| Error::Input(format!("output directory {out_dir:?}: {e}")))
}

/// Run `generators` on `inputs` and attach provenance. The result does not
/// depend on the order of `generators` or of the inputs.
pub fn plan(out_dir: &str, generators: &[&dyn Generator], inputs: &Inputs) -> Result<Plan, Error> {
    check_out_dir(out_dir)?;
    for f in inputs.files() {
        if path::is_within(&f.path, out_dir) {
            return Err(Error::Input(format!(
                "input {} lies in the output directory {out_dir}",
                f.path
            )));
        }
    }
    let mut gens: Vec<&dyn Generator> = generators.to_vec();
    gens.sort_by(|a, b| a.name().cmp(b.name()));
    if gens.is_empty() {
        return Err(Error::Input("no generator selected".into()));
    }
    for w in gens.windows(2) {
        if w[0].name() == w[1].name() {
            return Err(Error::Input(format!(
                "generator {} given twice",
                w[0].name()
            )));
        }
    }
    let input_refs = inputs.refs();
    let configuration = inputs.configuration().map(str::to_string);
    let mut files: Vec<PlannedFile> = Vec::new();
    let mut names = Vec::new();
    for g in gens {
        let gerr = |message: String| Error::Generator {
            generator: g.name().to_string(),
            message,
        };
        if !is_name(g.name()) {
            return Err(gerr("name must match [a-z0-9-]+".into()));
        }
        if !provenance::is_token(g.version()) {
            return Err(gerr(format!("invalid version {:?}", g.version())));
        }
        names.push((g.name().to_string(), g.version().to_string()));
        for out in g.generate(inputs).map_err(gerr)? {
            path::check(&out.path).map_err(|e| gerr(format!("output {:?}: {e}", out.path)))?;
            if out.path.ends_with(provenance::SIDECAR_SUFFIX) {
                return Err(gerr(format!(
                    "output {}: the suffix {} is reserved for sidecar files",
                    out.path,
                    provenance::SIDECAR_SUFFIX
                )));
            }
            let text = std::str::from_utf8(&out.body)
                .map_err(|_| gerr(format!("output {}: body is not UTF-8", out.path)))?;
            if text.contains('\r') {
                return Err(gerr(format!(
                    "output {}: body contains CR; use LF line ends",
                    out.path
                )));
            }
            let prov = Provenance {
                generator: g.name().to_string(),
                generator_version: g.version().to_string(),
                framework_version: FRAMEWORK_VERSION.to_string(),
                artifact: out.path.clone(),
                configuration: configuration.clone(),
                inputs: input_refs.clone(),
                body_sha256: sha256_hex(&out.body),
            };
            prov.validate().map_err(gerr)?;
            match out.format.style() {
                provenance::Style::Sidecar => {
                    files.push(PlannedFile {
                        path: format!("{}{}", out.path, provenance::SIDECAR_SUFFIX),
                        generator: g.name().to_string(),
                        bytes: prov.render_sidecar().into_bytes(),
                    });
                    files.push(PlannedFile {
                        path: out.path,
                        generator: g.name().to_string(),
                        bytes: out.body,
                    });
                }
                style => {
                    let mut bytes = prov.render_header(style).into_bytes();
                    bytes.extend_from_slice(&out.body);
                    files.push(PlannedFile {
                        path: out.path,
                        generator: g.name().to_string(),
                        bytes,
                    });
                }
            }
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if let Some(w) = files.windows(2).find(|w| w[0].path == w[1].path) {
        return Err(Error::Input(format!(
            "output {} is produced twice ({} and {})",
            w[0].path, w[0].generator, w[1].generator
        )));
    }
    // A file must not be both a file and a directory of another output.
    let all: BTreeSet<&str> = files.iter().map(|f| f.path.as_str()).collect();
    for f in &files {
        let mut p = f.path.as_str();
        while let Some((parent, _)) = p.rsplit_once('/') {
            if all.contains(parent) {
                return Err(Error::Input(format!(
                    "output {parent} is also a directory of {}",
                    f.path
                )));
            }
            p = parent;
        }
    }
    Ok(Plan {
        out_dir: out_dir.to_string(),
        files,
        generators: names,
        inputs: input_refs,
        configuration,
    })
}
