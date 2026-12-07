//! `kd-generate` command line (host tool, Issue E13-01).
//!
//! ```text
//! kd-generate generate [--root DIR] --out-dir REL --generator NAME... --input REL...
//!                      [--evidence-out REL | --no-evidence] [--issue KEY] [--requirement ID]...
//! kd-generate check    [--root DIR] --out-dir REL --generator NAME... --input REL...
//!                      [--evidence-out REL] [--issue KEY] [--requirement ID]...
//! kd-generate provenance FILE...
//! kd-generate list
//! ```
//!
//! All paths except `--root` and `provenance FILE` are relative to the root
//! (default: the current directory). The output therefore depends on the root
//! and the inputs, not on the directory the command is started from.
//!
//! Exit codes (docs/cli/contract.md §3.4, §5): 0 = generated / up to date,
//! 1 = `check` found stale, missing or extra files, 2 = usage or input error or
//! a refused overwrite, 3 = Git is needed for the evidence record but is not
//! available, 5 = I/O failure while writing.
//!
//! This internal command is the framework's own entry point. The user-facing
//! `katadrive generate` (E14-03) reads `katadrive.toml` and calls the library.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use kd_generate::evidence::{self, Mode, Outcome, RunContext};
use kd_generate::store::{self, Report};
use kd_generate::{Error, Generator, Inputs, Plan, generators, path, time};

const USAGE: &str = "usage:
  kd-generate generate [--root DIR] --out-dir REL --generator NAME... --input REL...
                       [--evidence-out REL | --no-evidence] [--issue KEY] [--requirement ID]...
  kd-generate check    [--root DIR] --out-dir REL --generator NAME... --input REL...
                       [--evidence-out REL] [--issue KEY] [--requirement ID]...
  kd-generate provenance FILE...
  kd-generate list";

fn usage_error(msg: &str) -> ExitCode {
    eprintln!("kd-generate: {msg}\n{USAGE}");
    ExitCode::from(2)
}

struct RunArgs {
    root: PathBuf,
    out_dir: String,
    generators: Vec<String>,
    inputs: Vec<String>,
    evidence_out: Option<String>,
    no_evidence: bool,
    issue: Option<String>,
    requirements: Vec<String>,
    /// The command line without `--root` (root-relative values only).
    cmd: String,
}

fn is_issue(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 6
        && b[0] == b'E'
        && b[1].is_ascii_digit()
        && b[2].is_ascii_digit()
        && b[3] == b'-'
        && b[4].is_ascii_digit()
        && b[5].is_ascii_digit()
}

fn is_requirement(s: &str) -> bool {
    match s.split_once('-') {
        Some((a, n)) => {
            (2..=5).contains(&a.len())
                && a.bytes().all(|c| c.is_ascii_uppercase())
                && n.len() == 2
                && n.bytes().all(|c| c.is_ascii_digit())
        }
        None => false,
    }
}

fn parse_run(mode: Mode, args: &[String]) -> Result<RunArgs, String> {
    let mut r = RunArgs {
        root: PathBuf::from("."),
        out_dir: String::new(),
        generators: Vec::new(),
        inputs: Vec::new(),
        evidence_out: None,
        no_evidence: false,
        issue: None,
        requirements: Vec::new(),
        cmd: format!("kd-generate {}", mode.command()),
    };
    let mut i = 0;
    while i < args.len() {
        let a = args[i].as_str();
        let mut value = || -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{a} needs a value"))
        };
        match a {
            "--root" => {
                r.root = PathBuf::from(value()?);
                i += 1;
                continue;
            }
            "--no-evidence" if mode == Mode::Generate => {
                r.no_evidence = true;
                r.cmd.push_str(" --no-evidence");
                i += 1;
                continue;
            }
            "--out-dir" => r.out_dir = value()?,
            "--generator" => r.generators.push(value()?),
            "--input" => r.inputs.push(value()?),
            "--evidence-out" => r.evidence_out = Some(value()?),
            "--issue" => {
                let v = value()?;
                if !is_issue(&v) {
                    return Err(format!("--issue {v:?}: expected a key like E13-01"));
                }
                r.issue = Some(v);
            }
            "--requirement" => {
                let v = value()?;
                if !is_requirement(&v) {
                    return Err(format!("--requirement {v:?}: expected an ID like GEN-01"));
                }
                if !r.requirements.contains(&v) {
                    r.requirements.push(v);
                }
            }
            other => return Err(format!("unknown argument {other:?}")),
        }
        // Options with a value: record them (all values are root-relative or tokens).
        r.cmd.push(' ');
        r.cmd.push_str(a);
        r.cmd.push(' ');
        r.cmd.push_str(&args[i]);
        i += 1;
    }
    if r.out_dir.is_empty() {
        return Err("--out-dir is required".into());
    }
    if r.generators.is_empty() {
        return Err("at least one --generator is required".into());
    }
    // Validate every recorded path before anything runs, so that the command
    // line copied into the evidence record holds root-relative paths only.
    path::check(&r.out_dir).map_err(|m| format!("--out-dir {:?}: {m}", r.out_dir))?;
    for p in &r.inputs {
        path::check(p).map_err(|m| format!("--input {p:?}: {m}"))?;
    }
    if r.no_evidence && r.evidence_out.is_some() {
        return Err("--no-evidence and --evidence-out exclude each other".into());
    }
    if let Some(e) = &r.evidence_out {
        path::check(e).map_err(|m| format!("--evidence-out {e:?}: {m}"))?;
        if path::check(&r.out_dir).is_ok() && path::is_within(e, &r.out_dir) {
            return Err("--evidence-out must not lie in the output directory".into());
        }
    }
    Ok(r)
}

fn git(root: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("cannot run git: {}", e.kind()))?;
    if !out.status.success() {
        return Err(format!("git {} failed", args.join(" ")));
    }
    Ok(out.stdout)
}

/// Commit, cleanliness, patch of uncommitted changes, untracked files present.
struct SourceState {
    commit: String,
    patch: Option<Vec<u8>>,
    untracked: bool,
}

fn source_state(root: &Path) -> Result<SourceState, String> {
    let commit = String::from_utf8_lossy(&git(root, &["rev-parse", "--verify", "HEAD"])?)
        .trim()
        .to_string();
    if !(commit.len() == 40 || commit.len() == 64) || !commit.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err("git rev-parse HEAD did not return a full commit id".into());
    }
    let status = git(root, &["status", "--porcelain=v1"])?;
    let untracked = status.split(|&b| b == b'\n').any(|l| l.starts_with(b"??"));
    let patch = if status.is_empty() {
        None
    } else {
        Some(git(root, &["diff", "--binary", "HEAD"])?)
    };
    Ok(SourceState {
        commit,
        patch,
        untracked,
    })
}

fn print_report(report: &Report) {
    for e in &report.entries {
        match e.detail {
            Some(d) => println!("{}\t{}\t{d}", e.status.as_str(), e.path),
            None => println!("{}\t{}", e.status.as_str(), e.path),
        }
    }
}

fn run(mode: Mode, args: &[String]) -> ExitCode {
    let a = match parse_run(mode, args) {
        Ok(a) => a,
        Err(m) => return usage_error(&m),
    };
    let started = time::now_unix();
    let started_at = time::rfc3339_utc(started);

    let want_evidence = match mode {
        Mode::Generate => !a.no_evidence,
        Mode::Check => a.evidence_out.is_some(),
    };
    let source = if want_evidence {
        match source_state(&a.root) {
            Ok(s) => Some(s),
            Err(m) => {
                eprintln!(
                    "kd-generate: the evidence record needs Git ({m}); run inside a Git work tree or pass --no-evidence"
                );
                return ExitCode::from(3);
            }
        }
    } else {
        None
    };

    // Plan and run.
    let mut plan: Option<Plan> = None;
    let result: Result<(Report, u8), Error> = (|| {
        let mut gens: Vec<Box<dyn Generator>> = Vec::new();
        for n in &a.generators {
            gens.push(
                generators::by_name(n)
                    .ok_or_else(|| Error::Input(format!("unknown generator {n:?}")))?,
            );
        }
        let refs: Vec<&dyn Generator> = gens.iter().map(|g| g.as_ref()).collect();
        let inputs = Inputs::load(&a.root, &a.inputs)?;
        let p = kd_generate::plan(&a.out_dir, &refs, &inputs)?;
        let report = match mode {
            Mode::Generate => store::write(&a.root, &p)?,
            Mode::Check => store::check(&a.root, &p)?,
        };
        plan = Some(p);
        let code = if report.is_clean() { 0 } else { 1 };
        Ok((report, code))
    })();

    let exit = match &result {
        Ok((report, code)) => {
            print_report(report);
            *code
        }
        Err(e) => {
            eprintln!("kd-generate: {}: {e}", e.code());
            e.exit_code()
        }
    };

    if let Some(src) = source {
        let finished_at = time::rfc3339_utc(time::now_unix().max(started));
        let hms = &started_at[11..19].replace(':', "");
        let run_id = format!(
            "{}-{}-{}-{hms}",
            &started_at[..10],
            a.issue
                .as_deref()
                .map(str::to_ascii_lowercase)
                .unwrap_or_else(|| "generate".into()),
            if mode == Mode::Generate {
                "run"
            } else {
                "check"
            },
        );
        let record_path = a
            .evidence_out
            .clone()
            .unwrap_or_else(|| format!("target/katadrive/evidence/{run_id}.evidence.json"));
        let mut worktree_patch = None;
        if let Some(patch) = &src.patch {
            let dir = record_path.rsplit_once('/').map(|(d, _)| d);
            let p = match dir {
                Some(d) => format!("{d}/{run_id}.worktree.patch"),
                None => format!("{run_id}.worktree.patch"),
            };
            if let Err(e) = store::write_atomic(&a.root, &p, patch) {
                eprintln!("kd-generate: {}: {e}", e.code());
                return ExitCode::from(5);
            }
            worktree_patch = Some((p, kd_generate::sha256_hex(patch)));
        }
        let ctx = RunContext {
            run_id,
            issue: a.issue.clone(),
            requirement_ids: a.requirements.clone(),
            started_at,
            finished_at,
            commit: src.commit,
            worktree_patch,
            os: std::env::consts::OS.to_string(),
            arch: std::env::consts::ARCH.to_string(),
            cmd: a.cmd.clone(),
            notes: src.untracked.then(|| {
                "The work tree had untracked files; worktree_patch (git diff HEAD) does not include them.".to_string()
            }),
        };
        let outcome = match &result {
            Ok((report, code)) => Outcome::Completed {
                report,
                exit_code: *code,
            },
            Err(e) => Outcome::Error {
                exit_code: e.exit_code(),
                message: e.to_string(),
            },
        };
        let rec = evidence::record(&ctx, mode, plan.as_ref(), &outcome);
        if let Err(e) = store::write_atomic(&a.root, &record_path, &evidence::to_bytes(&rec)) {
            eprintln!("kd-generate: {}: {e}", e.code());
            return ExitCode::from(5);
        }
        println!("evidence\t{record_path}");
    }
    ExitCode::from(exit)
}

fn provenance(files: &[String]) -> ExitCode {
    if files.is_empty() {
        return usage_error("provenance needs at least one FILE");
    }
    let mut failed = false;
    for f in files {
        let bytes = match std::fs::read(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("{f}: cannot read: {}", e.kind());
                return ExitCode::from(2);
            }
        };
        let parsed = kd_generate::Provenance::parse_embedded(&bytes)
            .map(|(p, body)| (p.body_matches(body), p))
            .or_else(|| {
                // Sidecar file, or a data file whose sidecar sits next to it.
                kd_generate::Provenance::parse_sidecar(&bytes)
                    .map(|p| (true, p))
                    .or_else(|| {
                        let side = std::fs::read(format!(
                            "{f}{}",
                            kd_generate::provenance::SIDECAR_SUFFIX
                        ))
                        .ok()?;
                        let p = kd_generate::Provenance::parse_sidecar(&side)?;
                        Some((p.body_matches(&bytes), p))
                    })
            });
        match parsed {
            Some((body_ok, p)) => {
                println!("{f}: generator {} {}", p.generator, p.generator_version);
                println!("{f}: framework kd-generate {}", p.framework_version);
                println!("{f}: artifact {}", p.artifact);
                println!(
                    "{f}: configuration {}",
                    p.configuration.as_deref().unwrap_or("-")
                );
                for i in &p.inputs {
                    println!(
                        "{f}: input {} sha256={} schema={} schema_version={}",
                        i.path,
                        i.sha256,
                        i.schema.as_deref().unwrap_or("-"),
                        i.schema_version.as_deref().unwrap_or("-")
                    );
                }
                println!(
                    "{f}: body {}",
                    if body_ok {
                        "matches body-sha256"
                    } else {
                        "DIFFERS from body-sha256 (edited by hand)"
                    }
                );
                failed |= !body_ok;
            }
            None => {
                println!("{f}: no valid provenance header (not a generated file)");
                failed = true;
            }
        }
    }
    ExitCode::from(if failed { 1 } else { 0 })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("generate") => run(Mode::Generate, &args[1..]),
        Some("check") => run(Mode::Check, &args[1..]),
        Some("provenance") => provenance(&args[1..]),
        Some("list") => {
            for g in generators::all() {
                println!("{} {}", g.name(), g.version());
            }
            ExitCode::SUCCESS
        }
        Some(other) => usage_error(&format!("unknown command {other:?}")),
        None => usage_error("missing command"),
    }
}
