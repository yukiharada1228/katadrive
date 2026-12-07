//! Helpers shared by the integration tests (std is available here).
#![allow(dead_code)] // not every test file uses every helper

use baseline_b::{
    Brightness, Command, CommandId, Decision, Event, FaultReason, Lux, Mode, Pending, State, decide,
};

pub fn b(p: u32) -> Brightness {
    Brightness::try_from(p).expect("test brightness in range")
}

pub fn id(n: u32) -> CommandId {
    CommandId::try_from(n).expect("test command ID in range")
}

pub fn lux(l: u32) -> Lux {
    Lux::try_from(l).expect("test lux in range")
}

pub fn pend(n: u32, target: u32) -> Option<Pending> {
    Some(Pending {
        id: id(n),
        target: b(target),
    })
}

pub fn manual(p: u32) -> Mode {
    Mode::Manual(b(p))
}

pub fn auto(p: u32) -> Mode {
    Mode::Auto(b(p))
}

pub const FAILED: Mode = Mode::Fault(FaultReason::ActuatorFailed);
pub const NO_RESPONSE: Mode = Mode::Fault(FaultReason::ActuatorNoResponse);

/// `st(mode, confirmed, pending, last_lux, next_id)`; `None` for unknown /
/// none / not received.
pub fn st(
    mode: Mode,
    confirmed: Option<u32>,
    pending: Option<Pending>,
    last_lux: Option<u32>,
    next: u32,
) -> State {
    State::from_parts(mode, confirmed.map(b), pending, last_lux.map(lux), id(next))
        .expect("test state is valid")
}

pub fn set(n: u32, p: u32) -> Command {
    Command::Set {
        id: id(n),
        brightness: b(p),
    }
}

pub fn off(n: u32) -> Command {
    Command::Off { id: id(n) }
}

/// Runs events from `start` and returns every decision.
pub fn run(start: State, events: &[Event]) -> Vec<Decision> {
    let mut s = start;
    events
        .iter()
        .map(|&e| {
            let d = decide(&s, e);
            s = d.next;
            d
        })
        .collect()
}
