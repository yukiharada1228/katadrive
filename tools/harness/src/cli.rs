//! Command-line interface of `kd-harness`.

use crate::golden;
use crate::runner::{self, Options, Status};
use std::path::PathBuf;
use std::time::Duration;

pub const USAGE: &str = "\
usage: kd-harness run --golden <file|dir> [--golden ...] [--out <report.json>]
                      [--timeout-ms <n>] [--source-commit <sha>] [--max-diffs <n>]
                      [--quiet] -- <adapter> [adapter args...]
       kd-harness list --golden <file|dir> [--golden ...]

run   Start <adapter> once per scenario, speak the KDH/1 protocol with it,
      compare every response with the golden oracle, print a text report and
      (with --out) write the JSON report. Directories are expanded to their
      *.jsonl files (non-recursive, sorted by name).
list  Validate the golden files and print one line per scenario.

Exit status: 0 = every scenario passed; 1 = at least one scenario failed,
errored or was not run; 2 = usage error or invalid golden input.
(docs/development/harness.md)";

/// Parsed `run` arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunArgs {
    pub golden: Vec<PathBuf>,
    pub out: Option<PathBuf>,
    pub timeout_ms: u64,
    pub source_commit: Option<String>,
    pub max_diffs: usize,
    pub quiet: bool,
    pub adapter: Vec<String>,
}

pub const DEFAULT_TIMEOUT_MS: u64 = 10_000;
pub const DEFAULT_MAX_DIFFS: usize = 20;

fn value(args: &[String], i: &mut usize, flag: &str) -> Result<String, String> {
    *i += 1;
    args.get(*i)
        .cloned()
        .ok_or_else(|| format!("{flag} needs a value"))
}

pub fn parse_run(args: &[String]) -> Result<RunArgs, String> {
    let mut r = RunArgs {
        golden: Vec::new(),
        out: None,
        timeout_ms: DEFAULT_TIMEOUT_MS,
        source_commit: None,
        max_diffs: DEFAULT_MAX_DIFFS,
        quiet: false,
        adapter: Vec::new(),
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--golden" => r
                .golden
                .push(PathBuf::from(value(args, &mut i, "--golden")?)),
            "--out" => r.out = Some(PathBuf::from(value(args, &mut i, "--out")?)),
            "--timeout-ms" => {
                r.timeout_ms = value(args, &mut i, "--timeout-ms")?
                    .parse()
                    .ok()
                    .filter(|n| *n > 0)
                    .ok_or("--timeout-ms needs a positive integer")?
            }
            "--source-commit" => r.source_commit = Some(value(args, &mut i, "--source-commit")?),
            "--max-diffs" => {
                r.max_diffs = value(args, &mut i, "--max-diffs")?
                    .parse()
                    .map_err(|_| "--max-diffs needs an integer")?
            }
            "--quiet" => r.quiet = true,
            "--" => {
                r.adapter = args[i + 1..].to_vec();
                break;
            }
            other => return Err(format!("unknown argument {other:?}")),
        }
        i += 1;
    }
    if r.golden.is_empty() {
        return Err("at least one --golden is required".to_string());
    }
    if r.adapter.is_empty() {
        return Err("the adapter command is required after --".to_string());
    }
    Ok(r)
}

fn parse_list(args: &[String]) -> Result<Vec<PathBuf>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--golden" => out.push(PathBuf::from(value(args, &mut i, "--golden")?)),
            other => return Err(format!("unknown argument {other:?}")),
        }
        i += 1;
    }
    if out.is_empty() {
        return Err("at least one --golden is required".to_string());
    }
    Ok(out)
}

/// Entry point; returns the process exit code.
pub fn main_with(args: &[String]) -> i32 {
    let Some((cmd, rest)) = args.split_first() else {
        eprintln!("{USAGE}");
        return 2;
    };
    match cmd.as_str() {
        "run" => {
            let ra = match parse_run(rest) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!("kd-harness: {e}\n\n{USAGE}");
                    return 2;
                }
            };
            let scenarios = match golden::load_all(&ra.golden) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("kd-harness: invalid golden input: {e}");
                    return 2;
                }
            };
            let report = runner::run(
                &scenarios,
                Options {
                    adapter: ra.adapter.clone(),
                    timeout: Duration::from_millis(ra.timeout_ms),
                    source_commit: ra.source_commit.clone(),
                },
            );
            if !ra.quiet {
                print!("{}", runner::to_text(&report, ra.max_diffs));
            }
            if let Some(out) = &ra.out {
                if let Some(parent) = out.parent().filter(|p| !p.as_os_str().is_empty())
                    && let Err(e) = std::fs::create_dir_all(parent)
                {
                    eprintln!("kd-harness: cannot create {}: {e}", parent.display());
                    return 2;
                }
                if let Err(e) = std::fs::write(out, runner::to_json(&report).to_pretty()) {
                    eprintln!("kd-harness: cannot write {}: {e}", out.display());
                    return 2;
                }
            }
            if report.overall() == Status::Passed {
                0
            } else {
                1
            }
        }
        "list" => {
            let paths = match parse_list(rest) {
                Ok(p) => p,
                Err(e) => {
                    eprintln!("kd-harness: {e}\n\n{USAGE}");
                    return 2;
                }
            };
            match golden::load_all(&paths) {
                Ok(scenarios) => {
                    for s in &scenarios {
                        println!(
                            "{} {} {} steps inject={} wide={} {} sha256:{}",
                            s.header.scenario_id,
                            s.kind(),
                            s.step_count(),
                            s.header.requires_state_injection,
                            s.header.requires_wide_values,
                            s.path.display(),
                            s.sha256
                        );
                    }
                    0
                }
                Err(e) => {
                    eprintln!("kd-harness: invalid golden input: {e}");
                    2
                }
            }
        }
        "-h" | "--help" | "help" => {
            println!("{USAGE}");
            0
        }
        other => {
            eprintln!("kd-harness: unknown command {other:?}\n\n{USAGE}");
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn parses_run_arguments() {
        let r = parse_run(&s(&[
            "--golden",
            "a",
            "--golden",
            "b",
            "--out",
            "o.json",
            "--timeout-ms",
            "5",
            "--",
            "x",
            "--y",
        ]))
        .unwrap();
        assert_eq!(r.golden, vec![PathBuf::from("a"), PathBuf::from("b")]);
        assert_eq!(r.out, Some(PathBuf::from("o.json")));
        assert_eq!(r.timeout_ms, 5);
        assert_eq!(r.adapter, s(&["x", "--y"]));
    }

    #[test]
    fn rejects_bad_run_arguments() {
        assert!(parse_run(&s(&["--", "x"])).is_err());
        assert!(parse_run(&s(&["--golden", "a"])).is_err());
        assert!(parse_run(&s(&["--golden", "a", "--timeout-ms", "0", "--", "x"])).is_err());
        assert!(parse_run(&s(&["--golden", "a", "--bogus", "--", "x"])).is_err());
        assert!(parse_run(&s(&["--golden"])).is_err());
    }
}
