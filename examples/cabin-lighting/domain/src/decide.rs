//! The pure decision function `decide` (Issue E08-02).
//!
//! Requirement IDs: CORE-03, CORE-04, LGT-003, LGT-004, LGT-005, RT-01. The
//! behaviour is the transition table `docs/requirements/lighting-transitions.csv`
//! (69 rows, 4 states x 9 events) of `docs/requirements/lighting.md` v1; the
//! structure follows ADR-0008 §3-§5.
//!
//! `decide` works in two steps (ADR-0008 X-1):
//!
//! 1. [`validate`] checks the raw event values and returns
//!    `Result<ValidEvent, InputError>`. `Err` is the only source of an ERROR
//!    decision, and it is checked before anything else, as priority 1 of the
//!    table rows requires (an out-of-range brightness is an ERROR even in
//!    FAULT, T-053).
//! 2. [`transition`] takes a validated event and returns a [`Transition`],
//!    which has no ERROR variant: the transition step cannot produce an input
//!    error.
//!
//! Rules kept by construction, checked by review and by the lints of this
//! crate (`Cargo.toml` `[lints.clippy]`):
//!
//! * Every `match` lists all variants explicitly. Wildcard arms are denied by
//!   `clippy::wildcard_enum_match_arm` and
//!   `clippy::match_wildcard_for_single_variants` (CORE-03, ADR-0008 D-5),
//!   so adding a state or an event variant is a compile/lint error here.
//! * No I/O, no clock, no global or mutable shared state: the crate is
//!   `no_std` with no dependencies and `unsafe` is forbidden; the function
//!   takes the state by reference and returns a new value (CORE-04). Time is
//!   not an input of the decision at all; deadline expiry arrives as the
//!   events INPUT_TIMEOUT and ACK_TIMEOUT from the deadline monitor
//!   (ADR-0004 §4, ADR-0008 S-7).
//! * No heap, no recursion, no loop, no retry: one call issues at most one
//!   command (RT-01, ADR-0008 D-4).
//!
//! Comments `T-nnn` name the rows of the transition table implemented by
//! each arm.

use crate::command::{Command, PendingCommand};
use crate::decision::{
    AcceptedReason, Decision, IgnoredReason, InputError, RejectedReason, SafeSideReason,
};
use crate::event::LightingEvent;
use crate::mode::{FaultReason, RequestedMode};
use crate::state::LightingState;
use crate::value::{AutoBrightness, Brightness, CommandId, Lux, OnBrightness, OutOfRange};

/// Decides one event (lighting.md §6). Pure: the same state and event always
/// give the same decision (CORE-04).
///
/// For REJECTED, IGNORED and ERROR the state is unchanged; use
/// [`Decision::next_state`] with `state` to get the state after the event.
pub fn decide(state: &LightingState, event: LightingEvent) -> Decision {
    match validate(event) {
        // T-002, T-005, T-008, T-011, T-014 and the other priority-1 rows of
        // the ERROR kind (20 rows).
        Err(e) => Decision::Error(e),
        Ok(valid) => match transition(state, valid) {
            Transition::Accepted {
                next,
                command,
                reason,
            } => Decision::Accepted {
                next,
                command,
                reason,
            },
            Transition::SafeSide {
                next,
                command,
                reason,
            } => Decision::SafeSide {
                next,
                command,
                reason,
            },
            Transition::Rejected(r) => Decision::Rejected(r),
            Transition::Ignored(r) => Decision::Ignored(r),
        },
    }
}

/// An event whose values passed the range checks (lighting.md §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ValidEvent {
    ReqOff,
    ReqManual(Brightness),
    ReqAuto,
    Sample(Lux),
    InputTimeout,
    AckOk(CommandId),
    AckFail(CommandId),
    AckTimeout(CommandId),
    Reset,
}

/// Step 1: range checks of the event values (guards
/// `BRIGHTNESS_OUT_OF_RANGE`, `LUX_OUT_OF_RANGE`, `COMMAND_ID_OUT_OF_RANGE`).
/// Values are never rounded, saturated or truncated (LGT-002.2, LGT-005.5).
fn validate(event: LightingEvent) -> Result<ValidEvent, InputError> {
    match event {
        LightingEvent::ReqOff => Ok(ValidEvent::ReqOff),
        LightingEvent::ReqManual { brightness } => Brightness::try_from(brightness)
            .map(ValidEvent::ReqManual)
            .map_err(|OutOfRange| InputError::InvalidBrightness),
        LightingEvent::ReqAuto => Ok(ValidEvent::ReqAuto),
        LightingEvent::Sample { lux } => Lux::try_from(lux)
            .map(ValidEvent::Sample)
            .map_err(|OutOfRange| InputError::InvalidSample),
        LightingEvent::InputTimeout => Ok(ValidEvent::InputTimeout),
        LightingEvent::AckOk { command_id } => command_id_of(command_id).map(ValidEvent::AckOk),
        LightingEvent::AckFail { command_id } => command_id_of(command_id).map(ValidEvent::AckFail),
        LightingEvent::AckTimeout { command_id } => {
            command_id_of(command_id).map(ValidEvent::AckTimeout)
        }
        LightingEvent::Reset => Ok(ValidEvent::Reset),
    }
}

/// 0 and 65536 and above are INVALID_COMMAND_ID (ADR-0008 R-1).
fn command_id_of(raw: u32) -> Result<CommandId, InputError> {
    CommandId::try_from(raw).map_err(|OutOfRange| InputError::InvalidCommandId)
}

/// Result of step 2. The same as [`Decision`] without the ERROR variant, so
/// the transition step cannot produce an input error (ADR-0008 X-1).
enum Transition {
    Accepted {
        next: LightingState,
        command: Command,
        reason: AcceptedReason,
    },
    SafeSide {
        next: LightingState,
        command: Command,
        reason: SafeSideReason,
    },
    Rejected(RejectedReason),
    Ignored(IgnoredReason),
}

/// Applies `CMD(t)` (lighting.md §5.3) to the state after the row's updates
/// and builds an ACCEPTED transition.
fn accepted_cmd(next: LightingState, target: Brightness, reason: AcceptedReason) -> Transition {
    let (next, command) = cmd(next, target);
    Transition::Accepted {
        next,
        command,
        reason,
    }
}

/// ACCEPTED with the fixed command NO_CHANGE.
const fn accepted_no_change(next: LightingState, reason: AcceptedReason) -> Transition {
    Transition::Accepted {
        next,
        command: Command::NoChange,
        reason,
    }
}

/// Applies `CMD(t)` to the state after the row's updates and builds a
/// SAFE_SIDE transition.
fn safe_side_cmd(next: LightingState, target: Brightness, reason: SafeSideReason) -> Transition {
    let (next, command) = cmd(next, target);
    Transition::SafeSide {
        next,
        command,
        reason,
    }
}

/// SAFE_SIDE with the fixed command NO_CHANGE.
const fn safe_side_no_change(next: LightingState, reason: SafeSideReason) -> Transition {
    Transition::SafeSide {
        next,
        command: Command::NoChange,
        reason,
    }
}

/// Step 2: the rows of the transition table for a validated event. Every
/// (event, requested mode) pair is an explicit arm; the rows of a pair are
/// tried in priority order.
#[allow(clippy::too_many_lines)] // one arm group per event keeps the table order
fn transition(s: &LightingState, event: ValidEvent) -> Transition {
    let s = *s;
    let mode = s.mode();
    match event {
        ValidEvent::ReqOff => match mode {
            // T-001, T-018, T-035
            RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => accepted_cmd(
                s.with_mode(RequestedMode::Off),
                Brightness::OFF,
                AcceptedReason::Ok,
            ),
            // T-052: the only FAULT row that may issue a command (LGT-003.4).
            RequestedMode::Fault(_) => {
                accepted_cmd(s, Brightness::OFF, AcceptedReason::FaultOffRequest)
            }
        },

        ValidEvent::ReqManual(b) => match mode {
            // T-003, T-020, T-037
            RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                accepted_cmd(s.with_mode(RequestedMode::Manual(b)), b, AcceptedReason::Ok)
            }
            // T-054 (LGT-003.1)
            RequestedMode::Fault(_) => Transition::Rejected(RejectedReason::FaultActive),
        },

        ValidEvent::ReqAuto => match mode {
            // T-004, T-021, T-038: auto(last ambient light), 20 if none.
            RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                let a = AutoBrightness::from_lux(s.last_lux());
                accepted_cmd(
                    s.with_mode(RequestedMode::Auto(a)),
                    a.brightness(),
                    AcceptedReason::Ok,
                )
            }
            // T-055 (LGT-003.1)
            RequestedMode::Fault(_) => Transition::Rejected(RejectedReason::FaultActive),
        },

        ValidEvent::Sample(lux) => {
            let s = s.with_last_lux(Some(lux));
            match mode {
                // T-006, T-023, T-057
                RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Fault(_) => {
                    accepted_no_change(s, AcceptedReason::Ok)
                }
                // T-040
                RequestedMode::Auto(_) => {
                    let a = AutoBrightness::from_lux(Some(lux));
                    accepted_cmd(
                        s.with_mode(RequestedMode::Auto(a)),
                        a.brightness(),
                        AcceptedReason::Ok,
                    )
                }
            }
        }

        ValidEvent::InputTimeout => {
            let s = s.with_last_lux(None);
            match mode {
                // T-007, T-024, T-041 (LGT-004.1)
                RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                    safe_side_cmd(
                        s.with_mode(RequestedMode::Off),
                        Brightness::OFF,
                        SafeSideReason::InputTimeoutSafeOff,
                    )
                }
                // T-058: FAULT keeps its mode and issues nothing (LGT-003.4).
                RequestedMode::Fault(_) => {
                    safe_side_no_change(s, SafeSideReason::InputTimeoutSafeOff)
                }
            }
        }

        ValidEvent::AckOk(id) => match matching_pending(&s, id) {
            // T-010, T-027, T-044, T-061 (LGT-005.3)
            None => Transition::Ignored(IgnoredReason::StaleOrDuplicateAck),
            Some(p) => {
                let s = s
                    .with_confirmed_output(Some(p.brightness()))
                    .with_pending(None);
                match mode {
                    // T-009, T-026, T-043: follow the current target (§5.3).
                    RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                        accepted_cmd(s, mode.target_output(), AcceptedReason::AckConfirmed)
                    }
                    // T-060 (LGT-003.4)
                    RequestedMode::Fault(_) => accepted_no_change(s, AcceptedReason::AckConfirmed),
                }
            }
        },

        ValidEvent::AckFail(id) => match matching_pending(&s, id) {
            // T-013, T-030, T-047, T-064 (LGT-005.3)
            None => Transition::Ignored(IgnoredReason::StaleOrDuplicateAck),
            // T-012, T-029, T-046 / T-063
            Some(_) => actuator_lost(
                s,
                FaultReason::ActuatorFailed,
                SafeSideReason::ActuatorFailed,
                SafeSideReason::FaultOffFailed,
            ),
        },

        ValidEvent::AckTimeout(id) => match matching_pending(&s, id) {
            // T-016, T-033, T-050, T-067 (LGT-005.3)
            None => Transition::Ignored(IgnoredReason::StaleAckTimeout),
            // T-015, T-032, T-049 / T-066
            Some(_) => actuator_lost(
                s,
                FaultReason::ActuatorNoResponse,
                SafeSideReason::ActuatorNoResponse,
                SafeSideReason::FaultOffNoResponse,
            ),
        },

        ValidEvent::Reset => match mode {
            // T-017, T-034, T-051
            RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => {
                Transition::Ignored(IgnoredReason::NotInFault)
            }
            RequestedMode::Fault(_) => {
                if recovery_condition(&s) {
                    // T-068 (LGT-003.2)
                    accepted_no_change(
                        s.with_mode(RequestedMode::Off),
                        AcceptedReason::ResetAccepted,
                    )
                } else {
                    // T-069 (LGT-003.2)
                    Transition::Rejected(RejectedReason::RecoveryConditionNotMet)
                }
            }
        },
    }
}

/// Guard `MATCHES_PENDING`: the pending command, if its ID equals `id`
/// (ADR-0008 R-2). Only the pending command is compared; there is no
/// history of earlier IDs.
fn matching_pending(s: &LightingState, id: CommandId) -> Option<PendingCommand> {
    match s.pending() {
        Some(p) if p.id() == id => Some(p),
        Some(_) | None => None,
    }
}

/// Guard `RECOVERY_CONDITION`: no pending command and the confirmed output
/// is 0 (off confirmed). An unknown confirmed output does not satisfy it.
fn recovery_condition(s: &LightingState) -> bool {
    match (s.pending(), s.confirmed_output()) {
        (None, Some(confirmed)) => confirmed.is_off(),
        (None, None) | (Some(_), Some(_) | None) => false,
    }
}

/// A matching failure acknowledgement or acknowledgement deadline
/// (LGT-005.4): the confirmed output becomes unknown and the pending command
/// is cleared. Outside FAULT the mode becomes FAULT and CMD(0) issues OFF
/// (LGT-003.3); in FAULT nothing is issued and nothing is retried
/// (LGT-003.4, RT-01).
fn actuator_lost(
    s: LightingState,
    fault: FaultReason,
    entering: SafeSideReason,
    in_fault: SafeSideReason,
) -> Transition {
    let s = s.with_confirmed_output(None).with_pending(None);
    match s.mode() {
        RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => safe_side_cmd(
            s.with_mode(RequestedMode::Fault(fault)),
            Brightness::OFF,
            entering,
        ),
        RequestedMode::Fault(_) => safe_side_no_change(s, in_fault),
    }
}

/// `CMD(t)` (lighting.md §5.3), judged on the state after the row's updates:
///
/// 1. a pending command exists: NO_CHANGE (the pending command is never
///    replaced, LGT-005.2);
/// 2. the confirmed output equals `target`: NO_CHANGE;
/// 3. otherwise issue OFF (t = 0) or SET (t >= 1) with the next command ID,
///    advance the next ID (65535 wraps to 1) and make it pending.
fn cmd(s: LightingState, target: Brightness) -> (LightingState, Command) {
    match (s.pending(), s.confirmed_output()) {
        (Some(_), Some(_) | None) => (s, Command::NoChange),
        (None, Some(confirmed)) if confirmed == target => (s, Command::NoChange),
        (None, Some(_) | None) => {
            let id = s.next_command_id();
            let command = match OnBrightness::try_from(target) {
                Ok(on) => Command::Set { id, brightness: on },
                // Only 0 is rejected, and brightness 0 is the OFF command.
                Err(OutOfRange) => Command::Off { id },
            };
            let next = s
                .with_pending(Some(PendingCommand::new(id, target)))
                .with_next_command_id(id.next());
            (next, command)
        }
    }
}
