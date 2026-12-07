//! evidence-v0 record of one generator run (docs/architecture/evidence.md,
//! docs/architecture/generation.md §7; requirement EVD-01).
//!
//! The library builds the record from values the caller collects (times,
//! commit, worktree state, platform); it reads no clock, environment or Git
//! state itself. The record binds the run to the source commit, the
//! configuration, the tool and generator versions, the input hashes and the
//! output hashes. It is written next to, not inside, the generated files.

use std::collections::BTreeMap;

use kd_graph::json::Value;

use crate::store::Report;
use crate::{FRAMEWORK_VERSION, Plan};

/// Mode of the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Write the output directory (`kind: generation`).
    Generate,
    /// Staleness check without writing (`kind: check`).
    Check,
}

impl Mode {
    pub fn command(self) -> &'static str {
        match self {
            Mode::Generate => "generate",
            Mode::Check => "check",
        }
    }
}

/// Values collected by the caller.
#[derive(Debug, Clone)]
pub struct RunContext {
    pub run_id: String,
    pub issue: Option<String>,
    pub requirement_ids: Vec<String>,
    pub started_at: String,
    pub finished_at: String,
    /// Full commit id of HEAD.
    pub commit: String,
    /// `None` when the work tree was clean; otherwise the root-relative path and
    /// SHA-256 of the saved patch of uncommitted changes.
    pub worktree_patch: Option<(String, String)>,
    pub os: String,
    pub arch: String,
    /// The command line, with root-relative paths only.
    pub cmd: String,
    pub notes: Option<String>,
}

/// How the run ended.
#[derive(Debug, Clone)]
pub enum Outcome<'a> {
    /// The run completed; `exit_code` is 0 or 1 (stale with `--check`).
    Completed { report: &'a Report, exit_code: u8 },
    /// The run was refused or failed (exit code 2 or 5).
    Error { exit_code: u8, message: String },
}

fn s(v: &str) -> Value {
    Value::Str(v.to_string())
}

fn opt(v: &Option<String>) -> Value {
    v.as_ref().map(|x| s(x)).unwrap_or(Value::Null)
}

fn obj(pairs: Vec<(&str, Value)>) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}

/// Build the record. `plan` is `None` if the run failed before planning.
pub fn record(ctx: &RunContext, mode: Mode, plan: Option<&Plan>, outcome: &Outcome) -> Value {
    let (exit_code, result, reason, result_reason) = match outcome {
        Outcome::Completed { report, exit_code } => {
            if *exit_code == 0 {
                (*exit_code, "passed", None, None)
            } else {
                let msg = format!(
                    "{} stale, {} missing, {} extra file(s) in the output directory",
                    report.count(crate::store::Status::Stale),
                    report.count(crate::store::Status::Missing),
                    report.count(crate::store::Status::Extra)
                );
                (*exit_code, "failed", None, Some(msg))
            }
        }
        Outcome::Error { exit_code, message } => (
            *exit_code,
            "error",
            Some(message.clone()),
            Some(format!("the run did not complete: {message}")),
        ),
    };

    let mut tools = vec![obj(vec![
        ("name", s("kd-generate")),
        ("version", s(FRAMEWORK_VERSION)),
        ("version_output", Value::Null),
    ])];
    if let Some(p) = plan {
        for (n, v) in &p.generators {
            tools.push(obj(vec![
                ("name", s(&format!("kd-generate/{n}"))),
                ("version", s(v)),
                ("version_output", Value::Null),
            ]));
        }
    }

    let inputs = plan
        .map(|p| {
            p.inputs
                .iter()
                .map(|i| {
                    obj(vec![
                        ("path", s(&i.path)),
                        ("sha256", s(&i.sha256)),
                        ("schema", opt(&i.schema)),
                        ("schema_version", opt(&i.schema_version)),
                    ])
                })
                .collect()
        })
        .unwrap_or_default();

    // Outputs: the files written (or already up to date) by a generate run.
    // A check run writes nothing and lists no outputs.
    let outputs = match (mode, outcome, plan) {
        (Mode::Generate, Outcome::Completed { report, .. }, Some(_)) => report
            .entries
            .iter()
            .filter_map(|e| {
                e.sha256.as_ref().map(|h| {
                    obj(vec![
                        ("path", s(&e.path)),
                        ("sha256", s(h)),
                        ("schema", Value::Null),
                        ("schema_version", Value::Null),
                    ])
                })
            })
            .collect(),
        _ => Vec::new(),
    };

    let config_id = plan
        .and_then(|p| p.configuration.clone())
        .unwrap_or_else(|| "none".to_string());

    let mut top = vec![
        ("schema", s("katadrive.evidence")),
        ("schema_version", s("0.1.0")),
        ("run_id", s(&ctx.run_id)),
        ("issue", opt(&ctx.issue)),
        (
            "requirement_ids",
            Value::Array(ctx.requirement_ids.iter().map(|r| s(r)).collect()),
        ),
        (
            "kind",
            s(match mode {
                Mode::Generate => "generation",
                Mode::Check => "check",
            }),
        ),
        (
            "producer",
            obj(vec![
                ("name", s("kd-generate")),
                ("version", s(FRAMEWORK_VERSION)),
                ("command", s(mode.command())),
            ]),
        ),
        (
            "actor",
            obj(vec![
                ("type", s("tool")),
                ("role", s(&format!("kd-generate {}", mode.command()))),
                ("ai_model", Value::Null),
            ]),
        ),
        ("site", s("local")),
        ("started_at", s(&ctx.started_at)),
        ("finished_at", s(&ctx.finished_at)),
        (
            "source",
            obj(vec![
                ("commit", s(&ctx.commit)),
                ("base_commit", Value::Null),
                ("head_commit", Value::Null),
                ("worktree_clean", Value::Bool(ctx.worktree_patch.is_none())),
                (
                    "worktree_patch",
                    match &ctx.worktree_patch {
                        None => Value::Null,
                        Some((p, h)) => obj(vec![("path", s(p)), ("sha256", s(h))]),
                    },
                ),
            ]),
        ),
        (
            "config",
            obj(vec![
                ("id", s(&config_id)),
                ("path", Value::Null),
                ("sha256", Value::Null),
            ]),
        ),
        ("tools", Value::Array(tools)),
        (
            "environment",
            obj(vec![
                ("os", s(&ctx.os)),
                ("arch", s(&ctx.arch)),
                ("target", Value::Null),
            ]),
        ),
        ("inputs", Value::Array(inputs)),
        (
            "commands",
            Value::Array(vec![obj(vec![
                ("id", s(mode.command())),
                ("execution", s("process")),
                ("cmd", s(&ctx.cmd)),
                ("cwd", s(".")),
                ("started_at", s(&ctx.started_at)),
                ("finished_at", s(&ctx.finished_at)),
                ("exit_code", Value::Int(i64::from(exit_code))),
                ("result", s(result)),
                ("reason", opt(&reason)),
                ("log", Value::Null),
            ])]),
        ),
        ("outputs", Value::Array(outputs)),
        ("result", s(result)),
        ("result_reason", opt(&result_reason)),
        ("supersedes", Value::Null),
    ];
    if let Some(n) = &ctx.notes {
        top.push(("notes", s(n)));
    }
    obj(top)
}

/// Serialized record (canonical JSON, sorted keys, LF).
pub fn to_bytes(v: &Value) -> Vec<u8> {
    kd_graph::json::to_canonical_bytes(v)
}
