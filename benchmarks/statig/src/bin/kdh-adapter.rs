//! KDH/1 adapter for baseline D (docs/development/harness.md §3).
//!
//! Passes the harness requests to the library and writes the results. It makes
//! no decisions: values are not clipped, rounded or corrected, and a value that
//! cannot be represented as `u32` is answered with `ERROR` (harness.md §3.6).
//!
//! Capabilities: decision, deadline, state, inject, wide.

use std::fmt::Write as _;
use std::io::{BufRead, Write};

use lighting_statig::{
    Brightness, Command, CommandId, Controller, DeadlineMonitor, DecisionKind, EventKind, Expired,
    FaultReason, Input, Lux, Mode, Notification, Pending, Reason, Snapshot,
};

const HELLO: &str = "KDH 1 statig-lighting decision deadline state inject wide";

/// Ends the adapter on a protocol error; the harness reports the scenario as `error`.
fn die(msg: &str) -> ! {
    eprintln!("kdh-adapter: {msg}");
    std::process::exit(2);
}

/// `-` (none) or a value.
fn opt(tok: &str) -> Option<&str> {
    (tok != "-").then_some(tok)
}

fn int<T: std::str::FromStr>(tok: &str) -> Result<T, String> {
    tok.parse()
        .map_err(|_| format!("not representable: {tok:?}"))
}

fn checked<T: TryFrom<u32>>(tok: &str) -> Result<T, String> {
    T::try_from(int::<u32>(tok)?).map_err(|_| format!("out of range: {tok:?}"))
}

fn or_dash<T: ToString>(v: Option<T>) -> String {
    v.map_or_else(|| "-".to_string(), |v| v.to_string())
}

fn decision_name(kind: DecisionKind) -> &'static str {
    match kind {
        DecisionKind::Accepted => "ACCEPTED",
        DecisionKind::SafeSide => "SAFE_SIDE",
        DecisionKind::Rejected => "REJECTED",
        DecisionKind::Ignored => "IGNORED",
        DecisionKind::Error => "ERROR",
    }
}

fn reason_name(reason: Reason) -> &'static str {
    match reason {
        Reason::Ok => "OK",
        Reason::AckConfirmed => "ACK_CONFIRMED",
        Reason::FaultOffRequest => "FAULT_OFF_REQUEST",
        Reason::ResetAccepted => "RESET_ACCEPTED",
        Reason::InputTimeoutSafeOff => "INPUT_TIMEOUT_SAFE_OFF",
        Reason::ActuatorFailed => "ACTUATOR_FAILED",
        Reason::ActuatorNoResponse => "ACTUATOR_NO_RESPONSE",
        Reason::FaultOffFailed => "FAULT_OFF_FAILED",
        Reason::FaultOffNoResponse => "FAULT_OFF_NO_RESPONSE",
        Reason::FaultActive => "FAULT_ACTIVE",
        Reason::RecoveryConditionNotMet => "RECOVERY_CONDITION_NOT_MET",
        Reason::NotInFault => "NOT_IN_FAULT",
        Reason::StaleOrDuplicateAck => "STALE_OR_DUPLICATE_ACK",
        Reason::StaleAckTimeout => "STALE_ACK_TIMEOUT",
        Reason::InvalidBrightness => "INVALID_BRIGHTNESS",
        Reason::InvalidSample => "INVALID_SAMPLE",
        Reason::InvalidCommandId => "INVALID_COMMAND_ID",
    }
}

fn fault_name(reason: FaultReason) -> &'static str {
    match reason {
        FaultReason::ActuatorFailed => "ACTUATOR_FAILED",
        FaultReason::ActuatorNoResponse => "ACTUATOR_NO_RESPONSE",
    }
}

fn command_fields(command: Command) -> String {
    match command {
        Command::NoChange => "NO_CHANGE - -".to_string(),
        Command::Set { id, brightness } => format!("SET {} {}", id.get(), brightness.get()),
        Command::Off { id } => format!("OFF {} -", id.get()),
    }
}

fn state_fields(s: &Snapshot) -> String {
    let (mode, param) = match s.mode {
        Mode::Off => ("OFF", "-".to_string()),
        Mode::Manual(b) => ("MANUAL", b.get().to_string()),
        Mode::Auto(b) => ("AUTO", b.get().to_string()),
        Mode::Fault(r) => ("FAULT", fault_name(r).to_string()),
    };
    format!(
        "{mode} {param} {} {} {} {} {}",
        or_dash(s.confirmed_output.map(Brightness::get)),
        or_dash(s.pending.map(|p| p.id.get())),
        or_dash(s.pending.map(|p| p.brightness.get())),
        or_dash(s.last_lux.map(Lux::get)),
        s.next_command_id.get()
    )
}

/// `INIT <mode> <mode_param> <confirmed> <pending.id> <pending.brightness> <last_lux> <next_id>`.
fn parse_init(f: &[&str]) -> Result<Snapshot, String> {
    let [mode, param, confirmed, pid, pb, lux, next] = f else {
        return Err("INIT needs 7 fields".to_string());
    };
    let mode = match (*mode, opt(param)) {
        ("OFF", None) => Mode::Off,
        ("MANUAL", Some(b)) => Mode::Manual(checked(b)?),
        ("AUTO", Some(b)) => Mode::Auto(checked(b)?),
        ("FAULT", Some("ACTUATOR_FAILED")) => Mode::Fault(FaultReason::ActuatorFailed),
        ("FAULT", Some("ACTUATOR_NO_RESPONSE")) => Mode::Fault(FaultReason::ActuatorNoResponse),
        _ => return Err(format!("bad mode {mode} {param}")),
    };
    let pending = match (opt(pid), opt(pb)) {
        (None, None) => None,
        (Some(id), Some(b)) => Some(Pending {
            id: checked(id)?,
            brightness: checked(b)?,
        }),
        _ => return Err("pending needs both id and brightness".to_string()),
    };
    Ok(Snapshot {
        mode,
        confirmed_output: opt(confirmed).map(checked).transpose()?,
        pending,
        last_lux: opt(lux).map(checked).transpose()?,
        next_command_id: checked::<CommandId>(next)?,
    })
}

/// `EVENT <seq> <type> <arg>` to an input; `Err` becomes an `ERROR` reply.
fn parse_event(ty: &str, arg: &str) -> Result<Input, String> {
    let value = || {
        opt(arg)
            .ok_or_else(|| format!("{ty} needs a value"))
            .and_then(int::<u32>)
    };
    Ok(match ty {
        "REQ_OFF" => Input::ReqOff,
        "REQ_MANUAL" => Input::ReqManual {
            brightness: value()?,
        },
        "REQ_AUTO" => Input::ReqAuto,
        "SAMPLE" => Input::Sample { lux: value()? },
        "INPUT_TIMEOUT" => Input::InputTimeout,
        "ACK_OK" => Input::AckOk {
            command_id: value()?,
        },
        "ACK_FAIL" => Input::AckFail {
            command_id: value()?,
        },
        "ACK_TIMEOUT" => Input::AckTimeout {
            command_id: value()?,
        },
        "RESET" => Input::Reset,
        _ => return Err(format!("unknown event {ty}")),
    })
}

/// `NOTIFY <seq> <t_ms> <event> <event_kind> <decision> <issued_id> <event_command_id>`.
fn parse_notify(f: &[&str]) -> Result<Notification, String> {
    let [t, event, kind, decision, issued, event_id] = f else {
        return Err("NOTIFY needs 7 fields".to_string());
    };
    let kind = match *kind {
        "REQUEST" => EventKind::Request,
        "SAMPLE" => EventKind::Sample,
        "OTHER" => EventKind::Other,
        _ => return Err(format!("bad event kind {kind}")),
    };
    let decision = match *decision {
        "ACCEPTED" => DecisionKind::Accepted,
        "SAFE_SIDE" => DecisionKind::SafeSide,
        "REJECTED" => DecisionKind::Rejected,
        "IGNORED" => DecisionKind::Ignored,
        "ERROR" => DecisionKind::Error,
        _ => return Err(format!("bad decision {decision}")),
    };
    // Only ACK_OK and ACK_FAIL stop a response deadline (§7.4). An id outside
    // 1..=65535 cannot belong to a running deadline.
    let response_to = match *event {
        "ACK_OK" | "ACK_FAIL" => opt(event_id).and_then(|id| checked::<CommandId>(id).ok()),
        _ => None,
    };
    Ok(Notification {
        t_ms: int(t)?,
        kind,
        decision,
        issued: opt(issued).map(checked).transpose()?,
        response_to,
    })
}

enum Session {
    None,
    Decision(Controller),
    Deadline(DeadlineMonitor),
}

fn respond(session: &mut Session, line: &str) -> Option<String> {
    let f: Vec<&str> = line.split(' ').collect();
    let result = match (f.as_slice(), &mut *session) {
        (["BEGIN", "decision", _id], _) => {
            *session = Session::Decision(Controller::new());
            Ok("OK".to_string())
        }
        (["BEGIN", "deadline", _id, start, input, ack], _) => (|| {
            let monitor = DeadlineMonitor::new(int(start)?, int(input)?, int(ack)?);
            *session = Session::Deadline(monitor);
            Ok("OK".to_string())
        })(),
        (["INIT", rest @ ..], Session::Decision(controller)) => parse_init(rest).map(|s| {
            *controller = Controller::from_snapshot(&s);
            "OK".to_string()
        }),
        (["EVENT", seq, ty, arg], Session::Decision(controller)) => {
            return Some(match parse_event(ty, arg) {
                Ok(input) => {
                    let d = controller.handle(input);
                    format!(
                        "RESULT {seq} {} {} {} {}",
                        decision_name(d.kind()),
                        reason_name(d.reason),
                        command_fields(d.command),
                        state_fields(&controller.snapshot())
                    )
                }
                Err(e) => format!("ERROR {seq} {e}"),
            });
        }
        (["NOTIFY", seq, rest @ ..], Session::Deadline(monitor)) => {
            parse_notify(rest).and_then(|n| {
                monitor.notify(&n).map_err(|e| format!("{e:?}"))?;
                Ok(format!("OK {seq}"))
            })
        }
        (["TICK", seq, t], Session::Deadline(monitor)) => int(t).and_then(|t| {
            let generated = monitor.advance(t).map_err(|e| format!("{e:?}"))?;
            let mut reply = format!("GENERATED {seq} {}", generated.len());
            for e in generated.iter() {
                match e {
                    Expired::InputTimeout => reply.push_str(" INPUT_TIMEOUT -"),
                    Expired::AckTimeout(id) => {
                        let _ = write!(reply, " ACK_TIMEOUT {}", id.get());
                    }
                }
            }
            Ok(reply)
        }),
        (["END"], _) => return None,
        _ => Err(format!("unexpected request {line:?}")),
    };
    Some(result.unwrap_or_else(|e| die(&e)))
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let mut reply = |line: &str| {
        writeln!(out, "{line}")
            .and_then(|()| out.flush())
            .unwrap_or_else(|_| std::process::exit(0));
    };
    reply(HELLO);
    let mut session = Session::None;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap_or_else(|e| die(&e.to_string()));
        match respond(&mut session, line.trim_end_matches('\r')) {
            Some(r) => reply(&r),
            None => std::process::exit(0),
        }
    }
}
