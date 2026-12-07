//! Helpers shared by the integration tests.
#![allow(dead_code)]

use lighting_statig::{
    Brightness, Command, CommandId, Controller, Decision, DecisionKind, Input, Lux, Mode, Pending,
    Reason, Snapshot,
};

pub fn b(v: u32) -> Brightness {
    Brightness::try_from(v).expect("valid brightness")
}

pub fn lux(v: u32) -> Lux {
    Lux::try_from(v).expect("valid lux")
}

pub fn id(v: u32) -> CommandId {
    CommandId::try_from(v).expect("valid command id")
}

/// A value for `Snapshot::pending` (hence the `Option`).
#[allow(clippy::unnecessary_wraps)]
pub fn pending(command_id: u32, brightness: u32) -> Option<Pending> {
    Some(Pending {
        id: id(command_id),
        brightness: b(brightness),
    })
}

/// A snapshot in `mode` with the other variables at their initial values.
pub fn state(mode: Mode) -> Snapshot {
    Snapshot {
        mode,
        ..Snapshot::INITIAL
    }
}

pub fn set(command_id: u32, brightness: u32) -> Command {
    Command::Set {
        id: id(command_id),
        brightness: b(brightness),
    }
}

pub fn off(command_id: u32) -> Command {
    Command::Off { id: id(command_id) }
}

/// Feeds `inputs` to a fresh controller and returns the decisions.
pub fn run(start: &Snapshot, inputs: &[Input]) -> (Controller, Vec<Decision>) {
    let mut c = Controller::from_snapshot(start);
    let decisions = inputs.iter().map(|&i| c.handle(i)).collect();
    (c, decisions)
}

/// Applies one input to `start`; returns the decision and the next state.
pub fn step(start: &Snapshot, input: Input) -> (Decision, Snapshot) {
    let mut c = Controller::from_snapshot(start);
    let d = c.handle(input);
    (d, c.snapshot())
}

/// Asserts a decision without a command and an unchanged state
/// (ERROR, REJECTED, IGNORED: lighting.md §5.5).
pub fn assert_unchanged(start: &Snapshot, input: Input, kind: DecisionKind, reason: Reason) {
    let (d, after) = step(start, input);
    assert_eq!(d.kind(), kind, "{input:?} in {start:?}");
    assert_eq!(d.reason, reason, "{input:?} in {start:?}");
    assert_eq!(d.command, Command::NoChange, "{input:?} in {start:?}");
    assert_eq!(&after, start, "{input:?} must not change the state");
}

/// Every input variant with a representative value (`v` for the payload).
pub fn all_inputs(v: u32) -> [Input; 9] {
    [
        Input::ReqOff,
        Input::ReqManual { brightness: v },
        Input::ReqAuto,
        Input::Sample { lux: v },
        Input::InputTimeout,
        Input::AckOk { command_id: v },
        Input::AckFail { command_id: v },
        Input::AckTimeout { command_id: v },
        Input::Reset,
    ]
}
