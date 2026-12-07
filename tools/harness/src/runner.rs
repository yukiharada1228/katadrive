//! Scenario runner: drives one adapter process per scenario, compares every
//! response with the oracle and builds the result report
//! (docs/development/harness.md §4, §5).

use crate::golden::{self, Body, DECISION_FIELDS, DeadlineItem, STATE_FIELDS, Scenario};
use crate::json::Json;
use crate::protocol::{Hello, PROTOCOL_NAME, PROTOCOL_VERSION, Session, decode, encode};
use std::time::Duration;

pub const REPORT_FORMAT: &str = "katadrive.harness.result";
pub const REPORT_FORMAT_VERSION: &str = "1.0.0";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Passed,
    Failed,
    NotRun,
    Error,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Passed => "passed",
            Status::Failed => "failed",
            Status::NotRun => "not_run",
            Status::Error => "error",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldDiff {
    pub field: String,
    pub expected: Json,
    pub actual: Json,
}

#[derive(Debug, Clone)]
pub struct StepResult {
    pub seq: i64,
    /// The request line sent to the adapter (identifies the input).
    pub request: String,
    pub diffs: Vec<FieldDiff>,
}

impl StepResult {
    pub fn passed(&self) -> bool {
        self.diffs.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct ScenarioResult {
    pub scenario_id: String,
    pub title: String,
    pub file: String,
    pub sha256: String,
    pub kind: &'static str,
    pub status: Status,
    /// Why the scenario is not_run or error.
    pub reason: Option<String>,
    pub steps_total: usize,
    pub steps: Vec<StepResult>,
    /// Oracle fields that the adapter could not report and were not compared.
    pub not_compared: Vec<String>,
    pub adapter_exit: Option<String>,
    pub adapter_stderr: Option<String>,
}

impl ScenarioResult {
    pub fn steps_failed(&self) -> usize {
        self.steps.iter().filter(|s| !s.passed()).count()
    }
}

#[derive(Debug, Clone)]
pub struct Options {
    pub adapter: Vec<String>,
    pub timeout: Duration,
    pub source_commit: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Report {
    pub options: Options,
    pub hello: Option<Hello>,
    pub inputs: Vec<(String, String)>,
    pub results: Vec<ScenarioResult>,
}

impl Report {
    pub fn count(&self, st: Status) -> usize {
        self.results.iter().filter(|r| r.status == st).count()
    }

    /// passed only when there is at least one scenario and every scenario passed.
    pub fn overall(&self) -> Status {
        if self.results.is_empty() {
            Status::NotRun
        } else if self.count(Status::Failed) > 0 {
            Status::Failed
        } else if self.count(Status::Error) > 0 {
            Status::Error
        } else if self.count(Status::NotRun) > 0 {
            Status::NotRun
        } else {
            Status::Passed
        }
    }
}

fn display_path(p: &std::path::Path) -> String {
    p.to_string_lossy().replace('\\', "/")
}

/// Run every scenario against the adapter.
pub fn run(scenarios: &[Scenario], options: Options) -> Report {
    let mut hello = None;
    let mut results = Vec::new();
    for s in scenarios {
        let (r, h) = run_scenario(s, &options);
        if hello.is_none() {
            hello = h;
        }
        results.push(r);
    }
    let inputs = scenarios
        .iter()
        .map(|s| (display_path(&s.path), s.sha256.clone()))
        .collect();
    Report {
        options,
        hello,
        inputs,
        results,
    }
}

/// Outcome of the in-session part of a scenario.
enum Abort {
    NotRun(String),
    Error(String),
}

fn run_scenario(s: &Scenario, options: &Options) -> (ScenarioResult, Option<Hello>) {
    let mut result = ScenarioResult {
        scenario_id: s.header.scenario_id.clone(),
        title: s.header.title.clone(),
        file: display_path(&s.path),
        sha256: s.sha256.clone(),
        kind: s.kind(),
        status: Status::Passed,
        reason: None,
        steps_total: s.step_count(),
        steps: Vec::new(),
        not_compared: Vec::new(),
        adapter_exit: None,
        adapter_stderr: None,
    };
    let mut session = match Session::spawn(&options.adapter, options.timeout) {
        Ok(sess) => sess,
        Err(e) => {
            result.status = Status::Error;
            result.reason = Some(e);
            return (result, None);
        }
    };
    let mut hello = None;
    let outcome = drive(s, &mut session, &mut result, &mut hello);
    // END is best effort: the adapter may already have exited.
    let _ = session.send("END");
    let (exit, exit_ok, stderr) = session.finish();
    result.adapter_exit = Some(exit.clone());
    if !stderr.is_empty() {
        result.adapter_stderr = Some(stderr);
    }
    match outcome {
        Err(Abort::NotRun(why)) => {
            result.status = Status::NotRun;
            result.reason = Some(why);
        }
        Err(Abort::Error(why)) => {
            result.status = Status::Error;
            result.reason = Some(why);
        }
        Ok(()) if !exit_ok => {
            result.status = Status::Error;
            result.reason = Some(format!("adapter did not exit cleanly after END ({exit})"));
        }
        Ok(()) => {
            result.status = if result.steps.iter().all(StepResult::passed) {
                Status::Passed
            } else {
                Status::Failed
            };
        }
    }
    (result, hello)
}

fn proto_err(e: impl std::fmt::Display) -> Abort {
    Abort::Error(e.to_string())
}

/// Expect a bare `OK` (BEGIN, INIT).
fn expect_ok(session: &mut Session, request: &str) -> Result<(), Abort> {
    let line = session.request(request).map_err(proto_err)?;
    if line == "OK" {
        Ok(())
    } else {
        Err(Abort::Error(format!(
            "expected \"OK\" in reply to {request:?}, got {line:?}"
        )))
    }
}

/// Split a response `<KEYWORD> <seq> <fields...>` and check keyword and seq.
fn split_response<'a>(line: &'a str, keyword: &str, seq: i64) -> Result<Vec<&'a str>, Abort> {
    let f: Vec<&str> = line.split(' ').collect();
    if f.len() < 2 || f[0] != keyword || f[1] != seq.to_string() {
        return Err(Abort::Error(format!(
            "expected \"{keyword} {seq} ...\", got {line:?}"
        )));
    }
    Ok(f[2..].to_vec())
}

fn drive(
    s: &Scenario,
    session: &mut Session,
    result: &mut ScenarioResult,
    hello_out: &mut Option<Hello>,
) -> Result<(), Abort> {
    let line = session
        .recv()
        .map_err(|e| Abort::Error(format!("no hello from adapter: {e}")))?;
    let hello = Hello::parse(&line).map_err(Abort::Error)?;
    *hello_out = Some(hello.clone());

    let needed = s.kind();
    if !hello.has(needed) {
        return Err(Abort::NotRun(format!(
            "adapter does not announce capability \"{needed}\""
        )));
    }
    if s.header.requires_wide_values && !hello.has("wide") {
        return Err(Abort::NotRun(
            "scenario requires_wide_values and the adapter does not announce \"wide\"".to_string(),
        ));
    }

    match &s.body {
        Body::Decision {
            initial_state,
            steps,
        } => {
            if s.header.requires_state_injection && !hello.has("inject") {
                return Err(Abort::NotRun(
                    "scenario requires_state_injection and the adapter does not announce \"inject\"".to_string(),
                ));
            }
            let with_state = hello.has("state");
            if !with_state {
                result.not_compared = STATE_FIELDS.iter().map(|f| f.to_string()).collect();
            }
            expect_ok(session, &format!("BEGIN decision {}", s.header.scenario_id))?;
            if hello.has("inject") {
                let fields: Vec<String> = initial_state.iter().map(|(_, v)| encode(v)).collect();
                expect_ok(session, &format!("INIT {}", fields.join(" ")))?;
            }
            let n_fields = DECISION_FIELDS.len() + if with_state { STATE_FIELDS.len() } else { 0 };
            for step in steps {
                let request = format!(
                    "EVENT {} {} {}",
                    step.seq,
                    step.event_type,
                    encode(&step.event_arg)
                );
                let line = session.request(&request).map_err(proto_err)?;
                let diffs = if line.starts_with("ERROR ") {
                    let rest = split_response(&line, "ERROR", step.seq)?;
                    vec![FieldDiff {
                        field: "adapter_error".to_string(),
                        expected: Json::Null,
                        actual: Json::str(rest.join(" ")),
                    }]
                } else {
                    let f = split_response(&line, "RESULT", step.seq)?;
                    if f.len() != n_fields {
                        return Err(Abort::Error(format!(
                            "RESULT {} has {} fields, {n_fields} expected (state capability: {with_state}): {line:?}",
                            step.seq,
                            f.len()
                        )));
                    }
                    step.expect
                        .iter()
                        .take(n_fields)
                        .zip(f)
                        .filter_map(|((name, expected), tok)| {
                            let actual = decode(tok);
                            (actual != *expected).then(|| FieldDiff {
                                field: name.clone(),
                                expected: expected.clone(),
                                actual,
                            })
                        })
                        .collect()
                };
                result.steps.push(StepResult {
                    seq: step.seq,
                    request,
                    diffs,
                });
            }
        }
        Body::Deadline {
            start_t_ms,
            input_deadline_ms,
            ack_deadline_ms,
            items,
        } => {
            expect_ok(
                session,
                &format!(
                    "BEGIN deadline {} {start_t_ms} {input_deadline_ms} {ack_deadline_ms}",
                    s.header.scenario_id
                ),
            )?;
            for item in items {
                match item {
                    DeadlineItem::Notify {
                        seq,
                        t_ms,
                        event,
                        event_kind,
                        decision,
                        issued_command_id,
                        event_command_id,
                    } => {
                        let request = format!(
                            "NOTIFY {seq} {t_ms} {event} {event_kind} {decision} {} {}",
                            encode(issued_command_id),
                            encode(event_command_id)
                        );
                        let line = session.request(&request).map_err(proto_err)?;
                        let f = split_response(&line, "OK", *seq)?;
                        if !f.is_empty() {
                            return Err(Abort::Error(format!(
                                "unexpected fields after \"OK {seq}\": {line:?}"
                            )));
                        }
                        result.steps.push(StepResult {
                            seq: *seq,
                            request,
                            diffs: Vec::new(),
                        });
                    }
                    DeadlineItem::Tick {
                        seq,
                        t_ms,
                        expect_generated,
                    } => {
                        let request = format!("TICK {seq} {t_ms}");
                        let line = session.request(&request).map_err(proto_err)?;
                        let f = split_response(&line, "GENERATED", *seq)?;
                        let actual = parse_generated(&f)
                            .map_err(|e| Abort::Error(format!("{e}: {line:?}")))?;
                        let diffs = if actual == *expect_generated {
                            Vec::new()
                        } else {
                            vec![FieldDiff {
                                field: "generated".to_string(),
                                expected: expect_generated.clone(),
                                actual,
                            }]
                        };
                        result.steps.push(StepResult {
                            seq: *seq,
                            request,
                            diffs,
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

/// `<n> (<type> <command_id|->)*n` into the canonical generated list.
fn parse_generated(f: &[&str]) -> Result<Json, String> {
    let (n, rest) = f.split_first().ok_or("missing count")?;
    let n: usize = n.parse().map_err(|_| format!("bad count {n:?}"))?;
    if rest.len() != 2 * n {
        return Err(format!(
            "{n} generated events need {} fields, got {}",
            2 * n,
            rest.len()
        ));
    }
    Ok(Json::Arr(
        rest.chunks_exact(2)
            .map(|p| golden::generated_entry(p[0], decode(p[1])))
            .collect(),
    ))
}

/// Machine-readable report (docs/development/harness.md §5).
pub fn to_json(report: &Report) -> Json {
    let scenarios = report
        .results
        .iter()
        .map(|r| {
            let steps = r
                .steps
                .iter()
                .map(|st| {
                    Json::obj(vec![
                        ("seq", Json::Int(st.seq)),
                        ("request", Json::str(&st.request)),
                        (
                            "status",
                            Json::str(if st.passed() { "passed" } else { "failed" }),
                        ),
                        (
                            "diffs",
                            Json::Arr(
                                st.diffs
                                    .iter()
                                    .map(|d| {
                                        Json::obj(vec![
                                            ("field", Json::str(&d.field)),
                                            ("expected", d.expected.clone()),
                                            ("actual", d.actual.clone()),
                                        ])
                                    })
                                    .collect(),
                            ),
                        ),
                    ])
                })
                .collect();
            let opt = |o: &Option<String>| o.as_ref().map(Json::str).unwrap_or(Json::Null);
            Json::obj(vec![
                ("scenario_id", Json::str(&r.scenario_id)),
                ("title", Json::str(&r.title)),
                ("file", Json::str(&r.file)),
                ("sha256", Json::str(&r.sha256)),
                ("kind", Json::str(r.kind)),
                ("status", Json::str(r.status.as_str())),
                ("reason", opt(&r.reason)),
                ("steps_total", Json::Int(r.steps_total as i64)),
                ("steps_run", Json::Int(r.steps.len() as i64)),
                ("steps_failed", Json::Int(r.steps_failed() as i64)),
                (
                    "not_compared",
                    Json::Arr(r.not_compared.iter().map(Json::str).collect()),
                ),
                ("adapter_exit", opt(&r.adapter_exit)),
                ("adapter_stderr", opt(&r.adapter_stderr)),
                ("steps", Json::Arr(steps)),
            ])
        })
        .collect();
    let adapter = Json::obj(vec![
        (
            "argv",
            Json::Arr(report.options.adapter.iter().map(Json::str).collect()),
        ),
        (
            "name",
            report
                .hello
                .as_ref()
                .map(|h| Json::str(&h.name))
                .unwrap_or(Json::Null),
        ),
        (
            "capabilities",
            report
                .hello
                .as_ref()
                .map(|h| Json::Arr(h.capabilities.iter().map(Json::str).collect()))
                .unwrap_or(Json::Null),
        ),
    ]);
    let sum = |f: &dyn Fn(&ScenarioResult) -> usize| {
        Json::Int(report.results.iter().map(f).sum::<usize>() as i64)
    };
    Json::obj(vec![
        ("format", Json::str(REPORT_FORMAT)),
        ("format_version", Json::str(REPORT_FORMAT_VERSION)),
        (
            "harness",
            Json::obj(vec![
                ("name", Json::str(env!("CARGO_PKG_NAME"))),
                ("version", Json::str(env!("CARGO_PKG_VERSION"))),
                (
                    "protocol",
                    Json::str(format!("{PROTOCOL_NAME}/{PROTOCOL_VERSION}")),
                ),
            ]),
        ),
        (
            "source_commit",
            report
                .options
                .source_commit
                .as_ref()
                .map(Json::str)
                .unwrap_or(Json::Null),
        ),
        ("adapter", adapter),
        (
            "timeout_ms",
            Json::Int(report.options.timeout.as_millis() as i64),
        ),
        (
            "inputs",
            Json::Arr(
                report
                    .inputs
                    .iter()
                    .map(|(p, h)| Json::obj(vec![("path", Json::str(p)), ("sha256", Json::str(h))]))
                    .collect(),
            ),
        ),
        ("overall", Json::str(report.overall().as_str())),
        (
            "summary",
            Json::obj(vec![
                ("scenarios", Json::Int(report.results.len() as i64)),
                ("passed", Json::Int(report.count(Status::Passed) as i64)),
                ("failed", Json::Int(report.count(Status::Failed) as i64)),
                ("not_run", Json::Int(report.count(Status::NotRun) as i64)),
                ("error", Json::Int(report.count(Status::Error) as i64)),
                ("steps_total", sum(&|r| r.steps_total)),
                ("steps_run", sum(&|r| r.steps.len())),
                ("steps_failed", sum(&|r| r.steps_failed())),
            ]),
        ),
        ("scenarios", Json::Arr(scenarios)),
    ])
}

/// Human-readable report: one line per scenario, one line per differing field.
pub fn to_text(report: &Report, max_diffs_per_scenario: usize) -> String {
    let mut out = String::new();
    for r in &report.results {
        let tag = match r.status {
            Status::Passed => "PASS   ",
            Status::Failed => "FAIL   ",
            Status::NotRun => "NOT_RUN",
            Status::Error => "ERROR  ",
        };
        out.push_str(&format!(
            "{tag} {} ({} kind, {}/{} steps run, {} failed) {}\n",
            r.scenario_id,
            r.kind,
            r.steps.len(),
            r.steps_total,
            r.steps_failed(),
            r.file
        ));
        if let Some(reason) = &r.reason {
            out.push_str(&format!("        reason: {reason}\n"));
        }
        let mut shown = 0;
        for st in r.steps.iter().filter(|s| !s.passed()) {
            for d in &st.diffs {
                if shown == max_diffs_per_scenario {
                    out.push_str("        ... (more differences in the JSON report)\n");
                    break;
                }
                out.push_str(&format!(
                    "        {} step {} [{}] {}: expected {} actual {}\n",
                    r.scenario_id,
                    st.seq,
                    st.request,
                    d.field,
                    d.expected.to_compact(),
                    d.actual.to_compact()
                ));
                shown += 1;
            }
            if shown == max_diffs_per_scenario {
                break;
            }
        }
        if !r.not_compared.is_empty() {
            out.push_str(&format!(
                "        not compared: {}\n",
                r.not_compared.join(", ")
            ));
        }
    }
    out.push_str(&format!(
        "summary: {} scenarios, {} passed, {} failed, {} not_run, {} error; overall {}\n",
        report.results.len(),
        report.count(Status::Passed),
        report.count(Status::Failed),
        report.count(Status::NotRun),
        report.count(Status::Error),
        report.overall().as_str()
    ));
    out
}
