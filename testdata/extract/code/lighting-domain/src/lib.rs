//! Stand-in for the cabin-lighting domain types (ADR-0008 §1-§3), used only as
//! extractor input (E11-07). It contains exactly the DomainType, Variant and
//! Function nodes of the hand-written sample graph (E11-01). The reason-code
//! enums of ADR-0008 D-2 are not in the sample, so reason codes are plain `u8`.
#![no_std]

use core::num::NonZeroU16;

/// Brightness in percent (0..=100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brightness(u8);

/// Ambient light in lux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lux(u32);

/// Command ID (1..=65535, wraps to 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandId(NonZeroU16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FaultReason {
    ActuatorFailed,
    ActuatorNoResponse,
}

/// Requested mode (target, not the physical output).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Manual(Brightness),
    Auto(Brightness),
    Fault(FaultReason),
}

/// Confirmed output (observation).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfirmedOutput {
    Unknown,
    Known(Brightness),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingCommand {
    id: CommandId,
    target: Brightness,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    mode: Mode,
    confirmed: ConfirmedOutput,
    pending: Option<PendingCommand>,
    last_ambient: Option<Lux>,
    next_id: CommandId,
}

/// Events carry unvalidated integers (ADR-0008 E-1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    ReqOff,
    ReqManual { level: u32 },
    ReqAuto,
    Sample { lux: u32 },
    InputTimeout,
    AckOk { id: u32 },
    AckFail { id: u32 },
    AckTimeout { id: u32 },
    Reset,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    NoChange,
    Set { id: CommandId, level: Brightness },
    Off { id: CommandId },
}

#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    Accepted { next: State, command: Command, reason: u8 },
    SafeSide { next: State, command: Command, reason: u8 },
    Rejected(u8),
    Ignored(u8),
    Error(u8),
}

/// Decision function (ADR-0008 §3). The body is a placeholder: the extractor
/// does not analyse function bodies.
pub fn decide(state: &State, event: Event) -> Decision {
    let _ = (state, event);
    Decision::Ignored(0)
}
