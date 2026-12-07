//! `kd-graph` command line (host tool, Issue E11-03).
//!
//! ```text
//! kd-graph check [--digest] FILE...      full check (graph.md §9)
//! kd-graph normalize INPUT [-o OUTPUT]   write the canonical form (stdout by default)
//! kd-graph digest FILE...                graph content hash of canonical files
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
  kd-graph digest FILE...";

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

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((cmd, rest)) => match cmd.as_str() {
            "check" => check(rest),
            "normalize" => normalize(rest),
            "digest" => digest(rest),
            "-h" | "--help" | "help" => {
                println!("{USAGE}");
                ExitCode::SUCCESS
            }
            other => usage_error(&format!("unknown command {other}")),
        },
        None => usage_error("missing command"),
    }
}
