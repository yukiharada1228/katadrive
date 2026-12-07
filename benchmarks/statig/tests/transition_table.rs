//! Row-level tests driven by the transition table
//! `docs/requirements/lighting-transitions.csv` (lighting.md §6;
//! LGT-001 to LGT-005, verification method "遷移表の行単位テスト").
//!
//! For every row the test builds pre-states and inputs that satisfy the row's
//! guard (and not the guards of the earlier rows of the same state × event
//! pair), applies the input, and compares the decision kind, reason, command
//! and the whole next state with the values derived from the row's columns.
//! The expected values are derived here from the CSV text, independently of
//! the statig implementation.

mod common;

use std::collections::BTreeMap;

use common::{b, id, lux};
use lighting_statig::{
    Brightness, Command, Controller, FaultReason, Input, Mode, Pending, Snapshot, auto_brightness,
};

const TABLE: &str = include_str!("../../../docs/requirements/lighting-transitions.csv");

#[derive(Debug)]
struct Row<'a> {
    id: &'a str,
    state: &'a str,
    event: &'a str,
    priority: u32,
    guard: &'a str,
    decision: &'a str,
    next_state: &'a str,
    updates: &'a str,
    command: &'a str,
    reason: &'a str,
}

fn rows() -> Vec<Row<'static>> {
    let mut lines = TABLE.lines();
    assert_eq!(
        lines.next(),
        Some(
            "row_id,state,event,priority,guard,decision,next_state,updates,command,reason,requirements"
        )
    );
    lines
        .filter(|l| !l.is_empty())
        .map(|l| {
            let c: Vec<&str> = l.split(',').collect();
            assert_eq!(c.len(), 11, "{l}");
            Row {
                id: c[0],
                state: c[1],
                event: c[2],
                priority: c[3].parse().unwrap(),
                guard: c[4],
                decision: c[5],
                next_state: c[6],
                updates: c[7],
                command: c[8],
                reason: c[9],
            }
        })
        .collect()
}

/// `SAFE_SIDE` -> `SafeSide` (to compare with the `Debug` names).
fn camel(s: &str) -> String {
    s.split('_')
        .map(|w| {
            let mut cs = w.chars();
            cs.next().map_or_else(String::new, |f| {
                f.to_ascii_uppercase().to_string() + &cs.as_str().to_ascii_lowercase()
            })
        })
        .collect()
}

/// Pre-states of the given mode kind.
fn pre_states(kind: &str) -> Vec<Snapshot> {
    let mut out = Vec::new();
    for confirmed in [None, Some(b(0)), Some(b(30))] {
        for pending in [None, common::pending(7, 30), common::pending(7, 0)] {
            for last_lux in [None, Some(lux(500))] {
                for next in [1, 65535] {
                    let mode = match kind {
                        "OFF" => Mode::Off,
                        "MANUAL" => Mode::Manual(b(30)),
                        "AUTO" => Mode::Auto(auto_brightness(last_lux)),
                        "FAULT" => Mode::Fault(FaultReason::ActuatorNoResponse),
                        _ => panic!("unknown state {kind}"),
                    };
                    out.push(Snapshot {
                        mode,
                        confirmed_output: confirmed,
                        pending,
                        last_lux,
                        next_command_id: id(next),
                    });
                }
            }
        }
    }
    out
}

/// Inputs of the given event type (in range and out of range).
fn inputs(event: &str) -> Vec<Input> {
    let ids = [0, 1, 7, 8, 65535, 65536, u32::MAX];
    match event {
        "REQ_OFF" => vec![Input::ReqOff],
        "REQ_MANUAL" => [0, 1, 70, 100, 101, 255, 256, u32::MAX]
            .map(|brightness| Input::ReqManual { brightness })
            .to_vec(),
        "REQ_AUTO" => vec![Input::ReqAuto],
        "SAMPLE" => [0, 16, 17, 999, 1000, 100_000, 100_001, u32::MAX]
            .map(|lux| Input::Sample { lux })
            .to_vec(),
        "INPUT_TIMEOUT" => vec![Input::InputTimeout],
        "ACK_OK" => ids.map(|command_id| Input::AckOk { command_id }).to_vec(),
        "ACK_FAIL" => ids.map(|command_id| Input::AckFail { command_id }).to_vec(),
        "ACK_TIMEOUT" => ids
            .map(|command_id| Input::AckTimeout { command_id })
            .to_vec(),
        "RESET" => vec![Input::Reset],
        _ => panic!("unknown event {event}"),
    }
}

fn payload(input: Input) -> u32 {
    match input {
        Input::ReqManual { brightness: v }
        | Input::Sample { lux: v }
        | Input::AckOk { command_id: v }
        | Input::AckFail { command_id: v }
        | Input::AckTimeout { command_id: v } => v,
        _ => 0,
    }
}

/// The guard of §6.3, evaluated on the pre-state and the input.
fn guard_holds(guard: &str, s: &Snapshot, input: Input) -> bool {
    let v = payload(input);
    match guard {
        "ALWAYS" | "OTHERWISE" => true,
        "BRIGHTNESS_OUT_OF_RANGE" => v > 100,
        "LUX_OUT_OF_RANGE" => v > 100_000,
        "COMMAND_ID_OUT_OF_RANGE" => v == 0 || v > 65535,
        "MATCHES_PENDING" => s.pending.is_some_and(|p| u32::from(p.id.get()) == v),
        "RECOVERY_CONDITION" => s.pending.is_none() && s.confirmed_output == Some(Brightness::OFF),
        _ => panic!("unknown guard {guard}"),
    }
}

/// The expected decision and next state from the row's columns (§6.1, §5.3).
fn expected(row: &Row, s: &Snapshot, input: Input) -> (String, String, Command, Snapshot) {
    let v = payload(input);
    let mut next = *s;
    let mut manual = None;
    let mut automatic = None;
    let mut fault = None;
    if row.updates != "-" {
        for update in row.updates.split(';') {
            match update {
                "手動輝度:=要求輝度" => manual = Some(b(v)),
                "自動輝度:=auto(最終環境光)" => {
                    automatic = Some(auto_brightness(next.last_lux));
                }
                "自動輝度:=auto(照度)" => automatic = Some(auto_brightness(Some(lux(v)))),
                "最終環境光:=照度" => next.last_lux = Some(lux(v)),
                "最終環境光:=未受信" => next.last_lux = None,
                "確認済み出力:=不明" => next.confirmed_output = None,
                "確認済み出力:=保留中指令の目標輝度" => {
                    next.confirmed_output = Some(s.pending.expect("pending").brightness);
                }
                "保留中指令:=なし" => next.pending = None,
                "故障理由:=ACTUATOR_FAILED" => fault = Some(FaultReason::ActuatorFailed),
                "故障理由:=ACTUATOR_NO_RESPONSE" => {
                    fault = Some(FaultReason::ActuatorNoResponse);
                }
                _ => panic!("unknown update {update} in {}", row.id),
            }
        }
    }
    next.mode = match (row.next_state, s.mode) {
        ("OFF", _) => Mode::Off,
        ("MANUAL", Mode::Manual(old)) => Mode::Manual(manual.unwrap_or(old)),
        ("MANUAL", _) => Mode::Manual(manual.expect("manual brightness")),
        ("AUTO", Mode::Auto(old)) => Mode::Auto(automatic.unwrap_or(old)),
        ("AUTO", _) => Mode::Auto(automatic.expect("auto brightness")),
        ("FAULT", Mode::Fault(old)) => Mode::Fault(fault.unwrap_or(old)),
        ("FAULT", _) => Mode::Fault(fault.expect("fault reason")),
        (other, _) => panic!("unknown next state {other}"),
    };
    let target = match row.command {
        "NO_CHANGE" => None,
        "CMD(0)" => Some(Brightness::OFF),
        "CMD(要求輝度)" => Some(b(v)),
        "CMD(自動輝度)" => match next.mode {
            Mode::Auto(a) => Some(a),
            _ => panic!("CMD(自動輝度) outside AUTO in {}", row.id),
        },
        "CMD(目標出力)" => Some(match next.mode {
            Mode::Off | Mode::Fault(_) => Brightness::OFF,
            Mode::Manual(t) | Mode::Auto(t) => t,
        }),
        other => panic!("unknown command {other}"),
    };
    let command = match target {
        None => Command::NoChange,
        Some(t) if next.pending.is_some() || next.confirmed_output == Some(t) => Command::NoChange,
        Some(t) => {
            let cid = next.next_command_id;
            next.next_command_id = cid.next();
            next.pending = Some(Pending {
                id: cid,
                brightness: t,
            });
            if t.is_off() {
                Command::Off { id: cid }
            } else {
                Command::Set {
                    id: cid,
                    brightness: t,
                }
            }
        }
    };
    (camel(row.decision), camel(row.reason), command, next)
}

#[test]
fn every_row_of_the_transition_table_matches() {
    let rows = rows();
    assert_eq!(rows.len(), 69, "lighting.md §6.1: 69 rows");
    let mut groups: BTreeMap<(&str, &str), Vec<&Row>> = BTreeMap::new();
    for row in &rows {
        groups.entry((row.state, row.event)).or_default().push(row);
    }
    assert_eq!(groups.len(), 36, "4 states x 9 events");

    let mut cases_per_row: BTreeMap<&str, usize> = BTreeMap::new();
    let mut failures = Vec::new();
    for ((state, event), group) in &groups {
        for s in pre_states(state) {
            for input in inputs(event) {
                // The first row (by priority) whose guard holds applies.
                let mut sorted = group.clone();
                sorted.sort_by_key(|r| r.priority);
                let row = sorted
                    .iter()
                    .find(|r| guard_holds(r.guard, &s, input))
                    .expect("ALWAYS/OTHERWISE closes every group");
                *cases_per_row.entry(row.id).or_default() += 1;

                let (kind, reason, command, next) = expected(row, &s, input);
                let mut c = Controller::from_snapshot(&s);
                let d = c.handle(input);
                let actual = (
                    format!("{:?}", d.kind()),
                    format!("{:?}", d.reason),
                    d.command,
                    c.snapshot(),
                );
                if actual != (kind.clone(), reason.clone(), command, next) {
                    failures.push(format!(
                        "{} {input:?} from {s:?}: expected {kind} {reason} {command:?} {next:?}, got {actual:?}",
                        row.id
                    ));
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} mismatches:\n{}",
        failures.len(),
        failures.join("\n")
    );
    let missing: Vec<&str> = rows
        .iter()
        .map(|r| r.id)
        .filter(|id| !cases_per_row.contains_key(id))
        .collect();
    assert!(missing.is_empty(), "rows never exercised: {missing:?}");
    // 4 states x 36 pre-states x 41 inputs (README §7).
    assert_eq!(cases_per_row.values().sum::<usize>(), 5904);
}
