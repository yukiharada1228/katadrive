//! `KDH/1` adapter for baseline B (Issue E05-03).
//!
//! Connects the library to the scenario runner `kd-harness` (E05-01,
//! docs/development/harness.md §3). The adapter only translates lines to
//! library calls and results back to lines. It makes no decisions, and it
//! never truncates, rounds or clamps values: a value that does not fit the
//! library's raw input type (`u32`) is answered with `ERROR`.
#![forbid(unsafe_code)]

use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use baseline_b::{
    Brightness, Command, CommandId, DeadlineMonitor, Decision, DecisionKind, Event, EventType,
    Expired, FaultReason, InputKind, Lux, Mode, Notification, Pending, State, decide,
};

const GREETING: &str = "KDH 1 baseline-b-rust decision deadline state inject wide";

/// Protocol violation by the runner: the adapter stops with a message.
struct Fatal(String);

fn fatal<T>(msg: impl Into<String>) -> Result<T, Fatal> {
    Err(Fatal(msg.into()))
}

enum Session {
    Idle,
    Decision(State),
    Deadline(DeadlineMonitor),
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fatal(msg)) => {
            eprintln!("baseline-b-adapter: {msg}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<(), Fatal> {
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    reply(&mut out, GREETING)?;
    let mut session = Session::Idle;
    for line in stdin.lock().lines() {
        let line = line.map_err(|e| Fatal(format!("read error: {e}")))?;
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            ["END"] => return Ok(()),
            ["BEGIN", "decision", _id] => {
                session = Session::Decision(State::initial());
                reply(&mut out, "OK")?;
            }
            ["BEGIN", "deadline", _id, start, input, ack] => {
                let monitor = DeadlineMonitor::with_deadlines(int(start)?, int(input)?, int(ack)?);
                session = Session::Deadline(monitor);
                reply(&mut out, "OK")?;
            }
            ["INIT", fields @ ..] => {
                let Session::Decision(state) = &mut session else {
                    return fatal("INIT outside a decision scenario");
                };
                *state = parse_state(fields)?;
                reply(&mut out, "OK")?;
            }
            ["EVENT", seq, ty, arg] => {
                let Session::Decision(state) = &mut session else {
                    return fatal("EVENT outside a decision scenario");
                };
                let answer = match parse_event(ty, arg) {
                    Ok(event) => {
                        let d = decide(state, event);
                        *state = d.next;
                        format_result(seq, &d)
                    }
                    Err(why) => format!("ERROR {seq} {why}"),
                };
                reply(&mut out, &answer)?;
            }
            ["NOTIFY", seq, t, event, kind, decision, issued, event_id] => {
                let Session::Deadline(monitor) = &mut session else {
                    return fatal("NOTIFY outside a deadline scenario");
                };
                let event = event_type(event).ok_or_else(|| Fatal(format!("event {event}")))?;
                if InputKind::of(event).name() != *kind {
                    return fatal(format!("event_kind {kind} does not match {}", event.name()));
                }
                let n = Notification {
                    event,
                    event_command_id: opt(event_id, |s| {
                        u32::try_from(int(s)?)
                            .map_err(|_| Fatal(format!("event_command_id {s} does not fit u32")))
                    })?,
                    decision: decision_kind(decision)
                        .ok_or_else(|| Fatal(format!("decision {decision}")))?,
                    issued: opt(issued, command_id)?,
                };
                monitor
                    .notify(int(t)?, n)
                    .map_err(|e| Fatal(format!("monitor: {e:?}")))?;
                reply(&mut out, &format!("OK {seq}"))?;
            }
            ["TICK", seq, t] => {
                let Session::Deadline(monitor) = &mut session else {
                    return fatal("TICK outside a deadline scenario");
                };
                let generated = monitor
                    .tick(int(t)?)
                    .map_err(|e| Fatal(format!("monitor: {e:?}")))?;
                let mut answer = format!("GENERATED {seq} {}", generated.len());
                for e in generated.iter() {
                    match e {
                        Expired::InputTimeout => answer.push_str(" INPUT_TIMEOUT -"),
                        Expired::AckTimeout(id) => {
                            answer.push_str(&format!(" ACK_TIMEOUT {}", id.get()));
                        }
                    }
                }
                reply(&mut out, &answer)?;
            }
            _ => return fatal(format!("unexpected line {line:?}")),
        }
    }
    fatal("input closed before END")
}

fn reply(out: &mut impl Write, line: &str) -> Result<(), Fatal> {
    writeln!(out, "{line}")
        .and_then(|()| out.flush())
        .map_err(|e| Fatal(format!("write error: {e}")))
}

fn int(tok: &str) -> Result<u64, Fatal> {
    tok.parse::<u64>()
        .map_err(|_| Fatal(format!("not a non-negative integer: {tok:?}")))
}

/// `-` is "none"; anything else goes through `f`.
fn opt<T>(tok: &str, f: impl FnOnce(&str) -> Result<T, Fatal>) -> Result<Option<T>, Fatal> {
    if tok == "-" {
        Ok(None)
    } else {
        f(tok).map(Some)
    }
}

fn command_id(tok: &str) -> Result<CommandId, Fatal> {
    u32::try_from(int(tok)?)
        .ok()
        .and_then(|raw| CommandId::try_from(raw).ok())
        .ok_or_else(|| Fatal(format!("not a command ID: {tok}")))
}

fn brightness(tok: &str) -> Result<Brightness, Fatal> {
    u32::try_from(int(tok)?)
        .ok()
        .and_then(|raw| Brightness::try_from(raw).ok())
        .ok_or_else(|| Fatal(format!("not a brightness: {tok}")))
}

fn lux(tok: &str) -> Result<Lux, Fatal> {
    u32::try_from(int(tok)?)
        .ok()
        .and_then(|raw| Lux::try_from(raw).ok())
        .ok_or_else(|| Fatal(format!("not an illuminance: {tok}")))
}

/// `INIT <mode> <mode_param> <confirmed> <pending.id> <pending.b> <lux> <next>`
fn parse_state(fields: &[&str]) -> Result<State, Fatal> {
    let [mode, param, confirmed, pid, pb, last_lux, next] = fields else {
        return fatal(format!("INIT needs 7 fields, got {}", fields.len()));
    };
    let mode = match (*mode, *param) {
        ("OFF", "-") => Mode::Off,
        ("MANUAL", p) => Mode::Manual(brightness(p)?),
        ("AUTO", p) => Mode::Auto(brightness(p)?),
        ("FAULT", "ACTUATOR_FAILED") => Mode::Fault(FaultReason::ActuatorFailed),
        ("FAULT", "ACTUATOR_NO_RESPONSE") => Mode::Fault(FaultReason::ActuatorNoResponse),
        _ => return fatal(format!("INIT mode {mode} {param}")),
    };
    let pending = match (*pid, *pb) {
        ("-", "-") => None,
        (id, b) => Some(Pending {
            id: command_id(id)?,
            target: brightness(b)?,
        }),
    };
    State::from_parts(
        mode,
        opt(confirmed, brightness)?,
        pending,
        opt(last_lux, lux)?,
        command_id(next)?,
    )
    .map_err(|e| Fatal(format!("INIT state: {e:?}")))
}

/// Parses `EVENT` arguments. `Err` is a value that cannot be handed to the
/// library unchanged (reported as `ERROR`, never truncated).
fn parse_event(ty: &str, arg: &str) -> Result<Event, String> {
    let value = || -> Result<u32, String> {
        let wide: u64 = arg
            .parse()
            .map_err(|_| format!("argument {arg:?} of {ty} is not a non-negative integer"))?;
        u32::try_from(wide).map_err(|_| format!("argument {arg} of {ty} does not fit u32"))
    };
    let none = || -> Result<(), String> {
        if arg == "-" {
            Ok(())
        } else {
            Err(format!("{ty} takes no argument, got {arg:?}"))
        }
    };
    Ok(match ty {
        "REQ_OFF" => none().map(|()| Event::ReqOff)?,
        "REQ_MANUAL" => Event::ReqManual(value()?),
        "REQ_AUTO" => none().map(|()| Event::ReqAuto)?,
        "SAMPLE" => Event::Sample(value()?),
        "INPUT_TIMEOUT" => none().map(|()| Event::InputTimeout)?,
        "ACK_OK" => Event::AckOk(value()?),
        "ACK_FAIL" => Event::AckFail(value()?),
        "ACK_TIMEOUT" => Event::AckTimeout(value()?),
        "RESET" => none().map(|()| Event::Reset)?,
        _ => return Err(format!("unknown event type {ty:?}")),
    })
}

fn event_type(name: &str) -> Option<EventType> {
    [
        EventType::ReqOff,
        EventType::ReqManual,
        EventType::ReqAuto,
        EventType::Sample,
        EventType::InputTimeout,
        EventType::AckOk,
        EventType::AckFail,
        EventType::AckTimeout,
        EventType::Reset,
    ]
    .into_iter()
    .find(|e| e.name() == name)
}

fn decision_kind(name: &str) -> Option<DecisionKind> {
    [
        DecisionKind::Accepted,
        DecisionKind::SafeSide,
        DecisionKind::Rejected,
        DecisionKind::Ignored,
        DecisionKind::Error,
    ]
    .into_iter()
    .find(|d| d.name() == name)
}

fn dash<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_string(), |x| x.to_string())
}

fn format_result(seq: &str, d: &Decision) -> String {
    let (kind, id, b) = match d.command {
        Command::NoChange => ("NO_CHANGE", None, None),
        Command::Set { id, brightness } => ("SET", Some(id.get()), Some(brightness.percent())),
        Command::Off { id } => ("OFF", Some(id.get()), None),
    };
    let s = &d.next;
    let param = match s.mode() {
        Mode::Off => "-".to_string(),
        Mode::Manual(b) | Mode::Auto(b) => b.percent().to_string(),
        Mode::Fault(r) => r.name().to_string(),
    };
    let pending = s.pending();
    format!(
        "RESULT {seq} {} {} {kind} {} {} {} {param} {} {} {} {} {}",
        d.kind.name(),
        d.reason.name(),
        dash(id),
        dash(b),
        s.mode().name(),
        dash(s.confirmed().map(Brightness::percent)),
        dash(pending.map(|p| p.id.get())),
        dash(pending.map(|p| p.target.percent())),
        dash(s.last_lux().map(Lux::get)),
        s.next_id().get(),
    )
}
