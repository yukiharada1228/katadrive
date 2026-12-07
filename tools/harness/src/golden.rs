//! Reader for the golden oracle files (testdata/golden/README.md §2, format 1.x).
//!
//! The harness only reads the oracle; it never derives or changes expectations.
//! Fields that are explanations (`why`, `expect.row`, `title`, `note`) are kept
//! out of the comparison (README §2: `why` and `expect.row` are not compared).

use crate::json::{self, Json};
use std::path::{Path, PathBuf};

pub const FORMAT_DECISION: &str = "katadrive.golden.lighting.decision";
pub const FORMAT_DEADLINE: &str = "katadrive.golden.lighting.deadline_monitor";
/// Major version of the golden format this harness understands.
pub const SUPPORTED_MAJOR: &str = "1";

/// The state fields of the decision oracle in protocol order
/// (docs/development/harness.md §3.3). `pending` is split into two fields.
pub const STATE_FIELDS: [&str; 7] = [
    "state.mode",
    "state.mode_param",
    "state.confirmed_output",
    "state.pending.command_id",
    "state.pending.brightness",
    "state.last_lux",
    "state.next_command_id",
];

/// The decision fields in protocol order.
pub const DECISION_FIELDS: [&str; 5] = [
    "decision",
    "reason",
    "command.kind",
    "command.command_id",
    "command.brightness",
];

#[derive(Debug, Clone)]
pub struct Header {
    pub scenario_id: String,
    pub title: String,
    pub format: String,
    pub format_version: String,
    pub requires_state_injection: bool,
    pub requires_wide_values: bool,
}

#[derive(Debug, Clone)]
pub struct DecisionStep {
    pub seq: i64,
    pub event_type: String,
    /// The single event argument (brightness, lux or command_id), or Null.
    pub event_arg: Json,
    /// Expected values in the order of `DECISION_FIELDS` then `STATE_FIELDS`.
    pub expect: Vec<(String, Json)>,
}

#[derive(Debug, Clone)]
pub enum DeadlineItem {
    Notify {
        seq: i64,
        t_ms: i64,
        event: String,
        event_kind: String,
        decision: String,
        issued_command_id: Json,
        event_command_id: Json,
    },
    Tick {
        seq: i64,
        t_ms: i64,
        /// Expected generated events as `[{"type":..,"command_id":..|null}]`.
        expect_generated: Json,
    },
}

#[derive(Debug, Clone)]
pub enum Body {
    Decision {
        /// Initial state in `STATE_FIELDS` order.
        initial_state: Vec<(String, Json)>,
        steps: Vec<DecisionStep>,
    },
    Deadline {
        start_t_ms: i64,
        input_deadline_ms: i64,
        ack_deadline_ms: i64,
        items: Vec<DeadlineItem>,
    },
}

#[derive(Debug, Clone)]
pub struct Scenario {
    pub path: PathBuf,
    pub sha256: String,
    pub header: Header,
    pub body: Body,
}

impl Scenario {
    pub fn kind(&self) -> &'static str {
        match self.body {
            Body::Decision { .. } => "decision",
            Body::Deadline { .. } => "deadline",
        }
    }

    pub fn step_count(&self) -> usize {
        match &self.body {
            Body::Decision { steps, .. } => steps.len(),
            Body::Deadline { items, .. } => items.len(),
        }
    }
}

#[derive(Debug)]
pub struct GoldenError(pub String);

impl std::fmt::Display for GoldenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

fn field<'a>(v: &'a Json, key: &str, ctx: &str) -> Result<&'a Json, GoldenError> {
    v.get(key)
        .ok_or_else(|| GoldenError(format!("{ctx}: missing \"{key}\"")))
}

fn str_field(v: &Json, key: &str, ctx: &str) -> Result<String, GoldenError> {
    field(v, key, ctx)?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| GoldenError(format!("{ctx}: \"{key}\" must be a string")))
}

fn int_field(v: &Json, key: &str, ctx: &str) -> Result<i64, GoldenError> {
    field(v, key, ctx)?
        .as_i64()
        .ok_or_else(|| GoldenError(format!("{ctx}: \"{key}\" must be an integer")))
}

fn opt_bool(v: &Json, key: &str, ctx: &str) -> Result<bool, GoldenError> {
    match v.get(key) {
        None => Ok(false),
        Some(Json::Bool(b)) => Ok(*b),
        Some(_) => Err(GoldenError(format!("{ctx}: \"{key}\" must be a boolean"))),
    }
}

/// A scalar the protocol can carry: null, integer or token-safe string.
fn scalar(v: &Json, ctx: &str) -> Result<Json, GoldenError> {
    match v {
        Json::Null | Json::Int(_) => Ok(v.clone()),
        Json::Str(s) if crate::protocol::is_token(s) => Ok(v.clone()),
        _ => Err(GoldenError(format!(
            "{ctx}: value {} cannot be carried by the adapter protocol",
            v.to_compact()
        ))),
    }
}

/// Flatten a state object into `STATE_FIELDS` order.
pub fn flatten_state(state: &Json, ctx: &str) -> Result<Vec<(String, Json)>, GoldenError> {
    let pending = field(state, "pending", ctx)?;
    let (pid, pb) = match pending {
        Json::Null => (Json::Null, Json::Null),
        p => (
            scalar(field(p, "command_id", ctx)?, ctx)?,
            scalar(field(p, "brightness", ctx)?, ctx)?,
        ),
    };
    let values = [
        scalar(field(state, "mode", ctx)?, ctx)?,
        scalar(field(state, "mode_param", ctx)?, ctx)?,
        scalar(field(state, "confirmed_output", ctx)?, ctx)?,
        pid,
        pb,
        scalar(field(state, "last_lux", ctx)?, ctx)?,
        scalar(field(state, "next_command_id", ctx)?, ctx)?,
    ];
    Ok(STATE_FIELDS
        .iter()
        .map(|f| f.to_string())
        .zip(values)
        .collect())
}

fn parse_decision_step(v: &Json, ctx: &str) -> Result<DecisionStep, GoldenError> {
    let seq = int_field(v, "seq", ctx)?;
    let event = field(v, "event", ctx)?;
    let event_type = str_field(event, "type", ctx)?;
    if !crate::protocol::is_token(&event_type) {
        return Err(GoldenError(format!(
            "{ctx}: event type {event_type:?} is not a protocol token"
        )));
    }
    let args: Vec<&Json> = ["brightness", "lux", "command_id"]
        .iter()
        .filter_map(|k| event.get(k))
        .collect();
    let event_arg = match args.as_slice() {
        [] => Json::Null,
        [a] => scalar(a, ctx)?,
        _ => {
            return Err(GoldenError(format!(
                "{ctx}: event has more than one argument"
            )));
        }
    };
    let expect = field(v, "expect", ctx)?;
    let command = field(expect, "command", ctx)?;
    let mut out = vec![
        (
            "decision".to_string(),
            scalar(field(expect, "decision", ctx)?, ctx)?,
        ),
        (
            "reason".to_string(),
            scalar(field(expect, "reason", ctx)?, ctx)?,
        ),
        (
            "command.kind".to_string(),
            scalar(field(command, "kind", ctx)?, ctx)?,
        ),
        (
            "command.command_id".to_string(),
            scalar(command.get("command_id").unwrap_or(&Json::Null), ctx)?,
        ),
        (
            "command.brightness".to_string(),
            scalar(command.get("brightness").unwrap_or(&Json::Null), ctx)?,
        ),
    ];
    out.extend(flatten_state(field(expect, "state", ctx)?, ctx)?);
    Ok(DecisionStep {
        seq,
        event_type,
        event_arg,
        expect: out,
    })
}

fn parse_deadline_item(v: &Json, kind: &str, ctx: &str) -> Result<DeadlineItem, GoldenError> {
    let seq = int_field(v, "seq", ctx)?;
    let t_ms = int_field(v, "t_ms", ctx)?;
    match kind {
        "notify" => {
            let tok = |key: &str| -> Result<String, GoldenError> {
                let s = str_field(v, key, ctx)?;
                if crate::protocol::is_token(&s) {
                    Ok(s)
                } else {
                    Err(GoldenError(format!(
                        "{ctx}: \"{key}\" is not a protocol token"
                    )))
                }
            };
            Ok(DeadlineItem::Notify {
                seq,
                t_ms,
                event: tok("event")?,
                event_kind: tok("event_kind")?,
                decision: tok("decision")?,
                issued_command_id: scalar(v.get("issued_command_id").unwrap_or(&Json::Null), ctx)?,
                event_command_id: scalar(v.get("event_command_id").unwrap_or(&Json::Null), ctx)?,
            })
        }
        "tick" => {
            let list = field(v, "expect_generated", ctx)?
                .as_array()
                .ok_or_else(|| {
                    GoldenError(format!("{ctx}: \"expect_generated\" must be an array"))
                })?;
            let mut items = Vec::new();
            for g in list {
                let ty = str_field(g, "type", ctx)?;
                if !crate::protocol::is_token(&ty) {
                    return Err(GoldenError(format!(
                        "{ctx}: generated type {ty:?} is not a protocol token"
                    )));
                }
                let id = scalar(g.get("command_id").unwrap_or(&Json::Null), ctx)?;
                items.push(generated_entry(&ty, id));
            }
            Ok(DeadlineItem::Tick {
                seq,
                t_ms,
                expect_generated: Json::Arr(items),
            })
        }
        other => Err(GoldenError(format!(
            "{ctx}: unexpected kind \"{other}\" in a deadline_monitor file"
        ))),
    }
}

/// Canonical form of one generated deadline event (used for both sides).
pub fn generated_entry(ty: &str, command_id: Json) -> Json {
    Json::obj(vec![("type", Json::str(ty)), ("command_id", command_id)])
}

/// Read and validate one golden file.
pub fn load_file(path: &Path) -> Result<Scenario, GoldenError> {
    let bytes = std::fs::read(path).map_err(|e| GoldenError(format!("{}: {e}", path.display())))?;
    let sha256 = crate::sha256::hex_digest(&bytes);
    let text = String::from_utf8(bytes)
        .map_err(|_| GoldenError(format!("{}: not UTF-8", path.display())))?;
    let mut lines = text
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty());
    let (_, first) = lines
        .next()
        .ok_or_else(|| GoldenError(format!("{}: empty file", path.display())))?;
    let ctx = format!("{}:1", path.display());
    let header_json = json::parse(first).map_err(|e| GoldenError(format!("{ctx}: {e}")))?;
    if header_json.get("kind").and_then(Json::as_str) != Some("header") {
        return Err(GoldenError(format!(
            "{ctx}: first line must have kind \"header\""
        )));
    }
    let format = str_field(&header_json, "format", &ctx)?;
    let format_version = str_field(&header_json, "format_version", &ctx)?;
    if format_version.split('.').next() != Some(SUPPORTED_MAJOR) {
        return Err(GoldenError(format!(
            "{ctx}: format_version {format_version} is not supported (major {SUPPORTED_MAJOR} expected)"
        )));
    }
    let scenario_id = str_field(&header_json, "scenario_id", &ctx)?;
    if !crate::protocol::is_token(&scenario_id) {
        return Err(GoldenError(format!(
            "{ctx}: scenario_id {scenario_id:?} is not a protocol token"
        )));
    }
    let header = Header {
        scenario_id,
        title: header_json
            .get("title")
            .and_then(Json::as_str)
            .unwrap_or("")
            .to_string(),
        format: format.clone(),
        format_version,
        requires_state_injection: opt_bool(&header_json, "requires_state_injection", &ctx)?,
        requires_wide_values: opt_bool(&header_json, "requires_wide_values", &ctx)?,
    };

    let mut expected_seq = 1;
    let mut check_seq = |seq: i64, ctx: &str| -> Result<(), GoldenError> {
        if seq != expected_seq {
            return Err(GoldenError(format!(
                "{ctx}: seq {seq} found, {expected_seq} expected (consecutive from 1)"
            )));
        }
        expected_seq += 1;
        Ok(())
    };

    let body = match format.as_str() {
        FORMAT_DECISION => {
            let initial_state = flatten_state(field(&header_json, "initial_state", &ctx)?, &ctx)?;
            let mut steps = Vec::new();
            for (n, line) in lines {
                let ctx = format!("{}:{}", path.display(), n + 1);
                let v = json::parse(line).map_err(|e| GoldenError(format!("{ctx}: {e}")))?;
                if v.get("kind").and_then(Json::as_str) != Some("step") {
                    return Err(GoldenError(format!("{ctx}: expected kind \"step\"")));
                }
                let step = parse_decision_step(&v, &ctx)?;
                check_seq(step.seq, &ctx)?;
                steps.push(step);
            }
            Body::Decision {
                initial_state,
                steps,
            }
        }
        FORMAT_DEADLINE => {
            let mut items = Vec::new();
            for (n, line) in lines {
                let ctx = format!("{}:{}", path.display(), n + 1);
                let v = json::parse(line).map_err(|e| GoldenError(format!("{ctx}: {e}")))?;
                let kind = str_field(&v, "kind", &ctx)?;
                let item = parse_deadline_item(&v, &kind, &ctx)?;
                let seq = match &item {
                    DeadlineItem::Notify { seq, .. } | DeadlineItem::Tick { seq, .. } => *seq,
                };
                check_seq(seq, &ctx)?;
                items.push(item);
            }
            Body::Deadline {
                start_t_ms: int_field(&header_json, "start_t_ms", &ctx)?,
                input_deadline_ms: int_field(&header_json, "input_deadline_ms", &ctx)?,
                ack_deadline_ms: int_field(&header_json, "ack_deadline_ms", &ctx)?,
                items,
            }
        }
        other => return Err(GoldenError(format!("{ctx}: unknown format \"{other}\""))),
    };
    Ok(Scenario {
        path: path.to_path_buf(),
        sha256,
        header,
        body,
    })
}

/// Expand files and directories (`*.jsonl`, non-recursive, sorted by name).
pub fn collect_paths(inputs: &[PathBuf]) -> Result<Vec<PathBuf>, GoldenError> {
    let mut out = Vec::new();
    for input in inputs {
        if input.is_dir() {
            let mut found: Vec<PathBuf> = std::fs::read_dir(input)
                .map_err(|e| GoldenError(format!("{}: {e}", input.display())))?
                .filter_map(|e| e.ok().map(|e| e.path()))
                .filter(|p| p.is_file() && p.extension().is_some_and(|x| x == "jsonl"))
                .collect();
            found.sort();
            if found.is_empty() {
                return Err(GoldenError(format!(
                    "{}: no *.jsonl files",
                    input.display()
                )));
            }
            out.extend(found);
        } else if input.is_file() {
            out.push(input.clone());
        } else {
            return Err(GoldenError(format!("{}: not found", input.display())));
        }
    }
    Ok(out)
}

/// Load every scenario; scenario IDs must be unique across the inputs.
pub fn load_all(inputs: &[PathBuf]) -> Result<Vec<Scenario>, GoldenError> {
    let mut scenarios: Vec<Scenario> = Vec::new();
    for path in collect_paths(inputs)? {
        let s = load_file(&path)?;
        if let Some(prev) = scenarios
            .iter()
            .find(|p| p.header.scenario_id == s.header.scenario_id)
        {
            return Err(GoldenError(format!(
                "duplicate scenario_id {} in {} and {}",
                s.header.scenario_id,
                prev.path.display(),
                s.path.display()
            )));
        }
        scenarios.push(s);
    }
    Ok(scenarios)
}
