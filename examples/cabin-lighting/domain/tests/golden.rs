//! Golden oracle (testdata/golden, format `katadrive.golden.lighting.decision`
//! 1.0.0, E06-02): every decision scenario `s*.jsonl` is replayed through
//! `decide` and the decision kind, reason code, command and next state of
//! every step must equal `expect` (Issue E08-02; LGT-001..LGT-005).
//!
//! The deadline-monitor oracles `m*.jsonl` are not decisions of the domain
//! and are not run here (E09/E15).
//!
//! State injection: `LightingState` has no public constructor from parts
//! (ADR-0008 S-8, A-3). A scenario whose `initial_state` differs from the
//! specification's initial state (S12, next command ID 65535) is reached by
//! replaying a prefix of events from the initial state through `decide`
//! itself (see [`reach`]); the reached state is compared with
//! `initial_state` before the scenario starts.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use kd_lighting_domain::{
    Command, LightingEvent, LightingState, RequestedMode, decide, mode::FaultReason,
};
use serde_json::{Value, json};

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../testdata/golden")
}

/// The state in the oracle's JSON form (README §2.1 "state").
fn state_json(s: &LightingState) -> Value {
    let (mode, param) = match s.mode() {
        RequestedMode::Off => ("OFF", Value::Null),
        RequestedMode::Manual(b) => ("MANUAL", json!(b.percent())),
        RequestedMode::Auto(a) => ("AUTO", json!(a.percent())),
        RequestedMode::Fault(FaultReason::ActuatorFailed) => ("FAULT", json!("ACTUATOR_FAILED")),
        RequestedMode::Fault(FaultReason::ActuatorNoResponse) => {
            ("FAULT", json!("ACTUATOR_NO_RESPONSE"))
        }
    };
    json!({
        "mode": mode,
        "mode_param": param,
        "confirmed_output": s.confirmed_output().map(|b| b.percent()),
        "pending": s.pending().map(|p| json!({
            "command_id": p.id().get(),
            "brightness": p.brightness().percent(),
        })),
        "last_lux": s.last_lux().map(|l| l.get()),
        "next_command_id": s.next_command_id().get(),
    })
}

fn command_json(c: Command) -> Value {
    match c {
        Command::NoChange => json!({"kind": "NO_CHANGE"}),
        Command::Set { id, brightness } => {
            json!({"kind": "SET", "command_id": id.get(), "brightness": brightness.percent()})
        }
        Command::Off { id } => json!({"kind": "OFF", "command_id": id.get()}),
    }
}

fn raw(v: &Value, key: &str) -> u32 {
    let n = v[key]
        .as_u64()
        .unwrap_or_else(|| panic!("event value {key} missing in {v}"));
    u32::try_from(n).unwrap_or_else(|_| panic!("event value {key}={n} does not fit u32"))
}

fn event(v: &Value) -> LightingEvent {
    match v["type"].as_str().expect("event.type") {
        "REQ_OFF" => LightingEvent::ReqOff,
        "REQ_MANUAL" => LightingEvent::ReqManual {
            brightness: raw(v, "brightness"),
        },
        "REQ_AUTO" => LightingEvent::ReqAuto,
        "SAMPLE" => LightingEvent::Sample { lux: raw(v, "lux") },
        "INPUT_TIMEOUT" => LightingEvent::InputTimeout,
        "ACK_OK" => LightingEvent::AckOk {
            command_id: raw(v, "command_id"),
        },
        "ACK_FAIL" => LightingEvent::AckFail {
            command_id: raw(v, "command_id"),
        },
        "ACK_TIMEOUT" => LightingEvent::AckTimeout {
            command_id: raw(v, "command_id"),
        },
        "RESET" => LightingEvent::Reset,
        other => panic!("unknown event type {other}"),
    }
}

/// Applies `events` from `s` and returns the resulting state.
fn replay(mut s: LightingState, events: &[LightingEvent]) -> LightingState {
    for &e in events {
        s = decide(&s, e).next_state(&s);
    }
    s
}

/// Reaches `target` from the initial state through `decide` only.
///
/// Supported targets: the initial state itself, and "OFF, off confirmed (0),
/// nothing pending, no ambient light, next command ID n" for n >= 3 (S12 uses
/// n = 65535). The prefix is cycles of REQ_MANUAL 1 / ACK_OK / REQ_OFF /
/// ACK_OK, each issuing two commands, preceded by REQ_OFF / ACK_OK (one
/// command) when n is even.
fn reach(target: &Value) -> LightingState {
    let initial = LightingState::initial();
    if *target == state_json(&initial) {
        return initial;
    }
    let n = target["next_command_id"].as_u64().expect("next_command_id");
    let shape = json!({
        "mode": "OFF", "mode_param": null, "confirmed_output": 0,
        "pending": null, "last_lux": null, "next_command_id": n,
    });
    assert_eq!(
        *target, shape,
        "initial_state not supported by the event-prefix injection"
    );
    assert!(n >= 3, "next_command_id {n} not supported");
    let mut s = initial;
    let mut issued: u64 = 1; // IDs used so far + 1 == next ID
    if n.is_multiple_of(2) {
        s = replay(s, &[LightingEvent::ReqOff]);
        s = replay(
            s,
            &[LightingEvent::AckOk {
                command_id: u32::from(s.pending().expect("OFF pending").id().get()),
            }],
        );
        issued += 1;
    }
    while issued < n {
        for e in [
            LightingEvent::ReqManual { brightness: 1 },
            LightingEvent::ReqOff,
        ] {
            s = replay(s, &[e]);
            let id = s.pending().expect("a command was issued").id().get();
            s = replay(
                s,
                &[LightingEvent::AckOk {
                    command_id: u32::from(id),
                }],
            );
            issued += 1;
        }
    }
    assert_eq!(state_json(&s), *target, "injected state");
    s
}

struct Outcome {
    scenario: String,
    steps: usize,
    injected: bool,
}

fn run_scenario(path: &Path) -> Outcome {
    let text = fs::read_to_string(path).expect("read scenario");
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let header: Value = serde_json::from_str(lines.next().expect("header")).expect("header JSON");
    assert_eq!(header["kind"], "header");
    assert_eq!(header["format"], "katadrive.golden.lighting.decision");
    assert_eq!(header["format_version"], "1.0.0");
    let scenario = header["scenario_id"]
        .as_str()
        .expect("scenario_id")
        .to_owned();
    let injected = header["requires_state_injection"].as_bool() == Some(true);

    let mut state = reach(&header["initial_state"]);
    let mut steps = 0;
    let mut mismatches = Vec::new();
    for (i, line) in lines.enumerate() {
        let step: Value = serde_json::from_str(line).expect("step JSON");
        assert_eq!(step["kind"], "step");
        assert_eq!(step["seq"].as_u64(), Some(i as u64 + 1), "{scenario} seq");
        let e = event(&step["event"]);
        let d = decide(&state, e);
        let next = d.next_state(&state);
        let expect = &step["expect"];
        let actual = json!({
            "decision": d.kind().name(),
            "reason": d.reason().name(),
            "command": command_json(d.command()),
            "state": state_json(&next),
        });
        let expected = json!({
            "decision": expect["decision"],
            "reason": expect["reason"],
            "command": expect["command"],
            "state": expect["state"],
        });
        if actual != expected {
            mismatches.push(format!(
                "{scenario}#{} ({}) event {e:?}\n  expected {expected}\n  actual   {actual}",
                i + 1,
                expect["row"]
            ));
        }
        state = next;
        steps += 1;
    }
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    Outcome {
        scenario,
        steps,
        injected,
    }
}

#[test]
fn golden_decision_scenarios_match() {
    let mut files: Vec<PathBuf> = fs::read_dir(golden_dir())
        .expect("testdata/golden")
        .map(|e| e.expect("dir entry").path())
        .filter(|p| {
            p.extension().is_some_and(|x| x == "jsonl")
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with('s'))
        })
        .collect();
    files.sort();
    let mut seen = BTreeSet::new();
    let mut total = 0;
    for f in &files {
        let o = run_scenario(f);
        println!(
            "{}: {} steps matched{}",
            o.scenario,
            o.steps,
            if o.injected {
                " (initial state reached by an event prefix)"
            } else {
                ""
            }
        );
        total += o.steps;
        seen.insert(o.scenario);
    }
    println!("{} scenarios, {total} steps matched", seen.len());
    // The oracle v1.0.0 has 13 decision scenarios S01..S13 (README §1).
    let expected: BTreeSet<String> = (1..=13).map(|i| format!("S{i:02}")).collect();
    assert_eq!(seen, expected, "every decision scenario was run");
}
