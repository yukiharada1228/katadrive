//! `kd-impact` command line (host tool, Issue E12-03).
//!
//! ```text
//! kd-impact analyze --base BASE.json --head HEAD.json \
//!     --base-commit HEX --head-commit HEX [-o OUTPUT]
//! kd-impact diff BASE.json HEAD.json [-o OUTPUT]
//! ```
//!
//! `analyze` writes an impact-v0 document; `diff` writes only the semantic
//! diff (`katadrive.semantic-diff` 0.1.0). Building the graphs from Git
//! revisions is the job of `katadrive impact` (E14-03), not of this command.
//!
//! Exit codes: 0 = the document was computed; 2 = input error (a document with
//! `status: input_error` / the diff error document is still written, F1) or a
//! usage / I/O error (nothing is written). The output contains no time,
//! environment value or file path.

use std::io::Write;
use std::process::ExitCode;

const USAGE: &str = "usage:
  kd-impact analyze --base BASE.json --head HEAD.json --base-commit HEX --head-commit HEX [-o OUTPUT]
  kd-impact diff BASE.json HEAD.json [-o OUTPUT]";

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("kd-impact: {msg}\n{USAGE}");
    ExitCode::from(2)
}

fn read(path: &str) -> Result<Vec<u8>, ExitCode> {
    std::fs::read(path).map_err(|e| {
        eprintln!("{path}: cannot read: {}", e.kind());
        ExitCode::from(2)
    })
}

fn write_out(out: Option<&str>, bytes: &[u8]) -> Result<(), ExitCode> {
    let res = match out {
        Some(p) => std::fs::write(p, bytes),
        None => std::io::stdout().lock().write_all(bytes),
    };
    res.map_err(|e| {
        eprintln!("kd-impact: cannot write output: {}", e.kind());
        ExitCode::from(2)
    })
}

#[derive(Default)]
struct Opts {
    positional: Vec<String>,
    named: std::collections::BTreeMap<&'static str, String>,
}

fn parse(args: &[String], names: &[&'static str]) -> Result<Opts, String> {
    let mut o = Opts::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if let Some(name) = names.iter().find(|n| **n == a.as_str()) {
            let v = it.next().ok_or_else(|| format!("{a} needs a value"))?;
            if o.named.insert(name, v.clone()).is_some() {
                return Err(format!("{a} given twice"));
            }
        } else if a.starts_with('-') {
            return Err(format!("unknown option {a}"));
        } else {
            o.positional.push(a.clone());
        }
    }
    Ok(o)
}

fn analyze(args: &[String]) -> ExitCode {
    let o = match parse(
        args,
        &["--base", "--head", "--base-commit", "--head-commit", "-o"],
    ) {
        Ok(o) => o,
        Err(m) => return usage_error(&m),
    };
    if !o.positional.is_empty() {
        return usage_error("analyze takes no positional arguments");
    }
    let get = |k: &str| o.named.get(k).map(String::as_str);
    let (Some(base), Some(head), Some(bc), Some(hc)) = (
        get("--base"),
        get("--head"),
        get("--base-commit"),
        get("--head-commit"),
    ) else {
        return usage_error("--base, --head, --base-commit and --head-commit are required");
    };
    for c in [bc, hc] {
        if !kd_impact::commit_ok(c) {
            return usage_error(&format!(
                "not a commit (40 or 64 lowercase hex digits): {c}"
            ));
        }
    }
    let (b, h) = match (read(base), read(head)) {
        (Ok(b), Ok(h)) => (b, h),
        (Err(c), _) | (_, Err(c)) => return c,
    };
    let commits = kd_impact::Commits {
        base: bc.to_string(),
        head: hc.to_string(),
    };
    let a = kd_impact::analyze(&b, &h, &commits);
    if let Err(c) = write_out(get("-o"), &a.to_bytes()) {
        return c;
    }
    if a.computed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(2)
    }
}

fn diff(args: &[String]) -> ExitCode {
    let o = match parse(args, &["-o"]) {
        Ok(o) => o,
        Err(m) => return usage_error(&m),
    };
    let [base, head] = o.positional.as_slice() else {
        return usage_error("diff needs BASE and HEAD");
    };
    let (b, h) = match (read(base), read(head)) {
        (Ok(b), Ok(h)) => (b, h),
        (Err(c), _) | (_, Err(c)) => return c,
    };
    let (code, v) = match kd_impact::diff::semantic_diff_value(&b, &h) {
        Ok(v) => (ExitCode::SUCCESS, v),
        Err(v) => (ExitCode::from(2), v),
    };
    if let Err(c) = write_out(
        o.named.get("-o").map(String::as_str),
        &kd_graph::json::to_canonical_bytes(&v),
    ) {
        return c;
    }
    code
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("analyze") => analyze(&args[1..]),
        Some("diff") => diff(&args[1..]),
        Some("-h" | "--help") => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => usage_error(&format!("unknown command {other}")),
        None => usage_error("missing command"),
    }
}
