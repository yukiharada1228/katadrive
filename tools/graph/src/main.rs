//! `kd-graph` command line (host tool, Issue E11-03).
//!
//! ```text
//! kd-graph check [--digest] FILE...      full check (graph.md §9)
//! kd-graph normalize INPUT [-o OUTPUT]   write the canonical form (stdout by default)
//! kd-graph digest FILE...                graph content hash of canonical files
//! kd-graph extract [OPTIONS]             extractor v0(b) (E11-07): cargo metadata + syn
//! ```
//!
//! Exit codes: 0 = success, 1 = the graph violates a rule, 2 = usage or I/O error.
//! Messages name files exactly as given on the command line; the tool adds no
//! absolute paths, user names or times to its output.

use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "usage:
  kd-graph check [--digest] FILE...
  kd-graph normalize INPUT [-o OUTPUT]
  kd-graph digest FILE...
  kd-graph extract [--manifest-path PATH] [--metadata FILE] [--root DIR]
                   [--package NAME]... [--config-name NAME] [--target TRIPLE|host]
                   [--features F[,F...]]... [--no-default-features] [--all-features]
                   [--cfg SPEC]... [--profile NAME] [--toolchain VERSION] [-o OUTPUT]";

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("kd-graph: {msg}\n{USAGE}");
    ExitCode::from(2)
}

fn read(path: &str) -> Result<Vec<u8>, ExitCode> {
    std::fs::read(path).map_err(|e| {
        eprintln!("{path}: cannot read: {}", e.kind());
        ExitCode::from(2)
    })
}

fn report(path: &str, errs: &[kd_graph::Diagnostic]) {
    for d in errs {
        println!("{path}: {d}");
    }
}

fn check(args: &[String]) -> ExitCode {
    let mut digest = false;
    let mut files = Vec::new();
    for a in args {
        match a.as_str() {
            "--digest" => digest = true,
            s if s.starts_with('-') => return usage_error(&format!("unknown option {s}")),
            s => files.push(s),
        }
    }
    if files.is_empty() {
        return usage_error("check needs at least one FILE");
    }
    let mut failed = false;
    for f in files {
        let raw = match read(f) {
            Ok(r) => r,
            Err(code) => return code,
        };
        match kd_graph::check_bytes(&raw) {
            Ok(doc) => {
                let mut line = format!(
                    "{f}: OK (nodes={}, edges={}, gaps={})",
                    doc.nodes.len(),
                    doc.edges.len(),
                    doc.analysis_gaps.len()
                );
                if digest {
                    line.push_str(&format!(" digest={}", kd_graph::graph_digest(&raw)));
                }
                println!("{line}");
            }
            Err(errs) => {
                failed = true;
                report(f, &errs);
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn normalize(args: &[String]) -> ExitCode {
    let mut input = None;
    let mut output = None;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-o" | "--output" => match it.next() {
                Some(o) => output = Some(o.as_str()),
                None => return usage_error("-o needs a file"),
            },
            s if s.starts_with('-') => {
                return usage_error(&format!("unknown option {s}"));
            }
            s if input.is_none() => input = Some(s),
            _ => return usage_error("normalize takes one INPUT"),
        }
    }
    let Some(input) = input else {
        return usage_error("normalize needs INPUT");
    };
    let raw = match read(input) {
        Ok(r) => r,
        Err(code) => return code,
    };
    let bytes = match kd_graph::normalize_bytes(&raw) {
        Ok(b) => b,
        Err(errs) => {
            report(input, &errs);
            return ExitCode::from(1);
        }
    };
    let written = match output {
        Some(o) => std::fs::write(o, &bytes).map_err(|e| (o, e)),
        None => std::io::stdout()
            .lock()
            .write_all(&bytes)
            .map_err(|e| ("<stdout>", e)),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err((o, e)) => {
            eprintln!("{o}: cannot write: {}", e.kind());
            ExitCode::from(2)
        }
    }
}

fn digest(args: &[String]) -> ExitCode {
    if args.is_empty() {
        return usage_error("digest needs at least one FILE");
    }
    let mut failed = false;
    for f in args {
        let raw = match read(f) {
            Ok(r) => r,
            Err(code) => return code,
        };
        match kd_graph::check_bytes(&raw) {
            Ok(_) => println!("{}  {f}", kd_graph::graph_digest(&raw)),
            Err(errs) => {
                failed = true;
                report(f, &errs);
            }
        }
    }
    if failed {
        ExitCode::from(1)
    } else {
        ExitCode::SUCCESS
    }
}

fn extract(args: &[String]) -> ExitCode {
    use kd_graph::extract::{self, ExtractError, Options, cargo};
    let mut manifest = String::from("Cargo.toml");
    let mut metadata_file = None;
    let mut output = None;
    let mut target = String::from("host");
    let mut opts = Options {
        root: ".".into(),
        packages: Vec::new(),
        config_name: "default".into(),
        target: String::new(),
        features: Vec::new(),
        default_features: true,
        all_features: false,
        cfg: Vec::new(),
        profile: "dev".into(),
        toolchain: None,
    };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let flag = a.as_str();
        if flag == "--no-default-features" {
            opts.default_features = false;
            continue;
        }
        if flag == "--all-features" {
            opts.all_features = true;
            continue;
        }
        let Some(v) = it.next() else {
            return usage_error(&format!("{flag} needs a value"));
        };
        match flag {
            "--manifest-path" => manifest = v.clone(),
            "--metadata" => metadata_file = Some(v.clone()),
            "--root" => opts.root = v.into(),
            "--package" | "-p" => opts.packages.push(v.clone()),
            "--config-name" => opts.config_name = v.clone(),
            "--target" => target = v.clone(),
            "--features" | "-F" => opts.features.extend(
                v.split([',', ' '])
                    .filter(|s| !s.is_empty())
                    .map(str::to_string),
            ),
            "--cfg" => opts.cfg.push(v.clone()),
            "--profile" => opts.profile = v.clone(),
            "--toolchain" => opts.toolchain = Some(v.clone()),
            "-o" | "--output" => output = Some(v.clone()),
            other => return usage_error(&format!("unknown option {other}")),
        }
    }
    let fail = |e: ExtractError| {
        eprintln!("kd-graph extract: {e}");
        match e {
            ExtractError::Invalid(_) => ExitCode::from(1),
            _ => ExitCode::from(2),
        }
    };
    opts.target = if target == "host" {
        match cargo::host_triple() {
            Ok(t) => t,
            Err(e) => return fail(e),
        }
    } else {
        target
    };
    let raw = match &metadata_file {
        Some(f) => match read(f) {
            Ok(r) => r,
            Err(code) => return code,
        },
        None => match cargo::run_cargo_metadata(std::path::Path::new(&manifest)) {
            Ok(r) => r,
            Err(e) => return fail(e),
        },
    };
    let doc = match cargo::parse_metadata(&raw).and_then(|m| extract::extract(&m, &opts)) {
        Ok(d) => d,
        Err(e) => return fail(e),
    };
    let bytes = doc.to_canonical_bytes();
    let written = match &output {
        Some(o) => std::fs::write(o, &bytes).map_err(|e| (o.as_str(), e)),
        None => std::io::stdout()
            .lock()
            .write_all(&bytes)
            .map_err(|e| ("<stdout>", e)),
    };
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err((o, e)) => {
            eprintln!("{o}: cannot write: {}", e.kind());
            ExitCode::from(2)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((cmd, rest)) => match cmd.as_str() {
            "check" => check(rest),
            "normalize" => normalize(rest),
            "digest" => digest(rest),
            "extract" => extract(rest),
            "-h" | "--help" | "help" => {
                println!("{USAGE}");
                ExitCode::SUCCESS
            }
            other => usage_error(&format!("unknown command {other}")),
        },
        None => usage_error("missing command"),
    }
}
