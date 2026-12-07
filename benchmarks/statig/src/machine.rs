//! The lighting control state machine written with statig (lighting.md §4–§6).
//!
//! Structure (hierarchical state machine):
//!
//! ```text
//! Top
//! ├── normal (superstate): rows shared by OFF, MANUAL and AUTO
//! │   ├── off
//! │   ├── manual { brightness }   (manual brightness, state-local storage)
//! │   └── auto   { brightness }   (automatic brightness, state-local storage)
//! └── fault { reason }            (fault reason, state-local storage)
//! ```
//!
//! - The request mode (LGT-001) is the statig `State` enum: exactly one of the
//!   four leaf states, and each carries its parameter as state-local storage.
//! - The rest of the state (§4: confirmed output, pending command, last lux,
//!   next command id) is the shared storage `Lighting` (LGT-005.1).
//! - A handler returns `Outcome<State>`; the decision (reason and command) is
//!   written to the context (`Option<Decision>`), because statig has no other
//!   output channel for a handler.
//! - Leaf states handle only what depends on their own data (the matching
//!   ACK_OK needs the target output; SAMPLE changes the AUTO brightness) and
//!   defer the rest to `normal` with `Super`.
//! - The command CMD(t) is decided inside the handler (`Lighting::issue`), not
//!   in entry actions: statig runs the entry action of the initial state on
//!   `init`, which would issue an OFF command at start-up (see README §5).

use statig::prelude::*;

use crate::model::{Command, Decision, Event, FaultReason, Pending, Reason};
use crate::values::{Brightness, CommandId, Lux, auto_brightness};

/// Shared storage of the state machine: the state variables other than the
/// request mode (§4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lighting {
    /// Output confirmed by a success response; `None` is "unknown".
    pub(crate) confirmed_output: Option<Brightness>,
    /// Pending command; `None` is "none".
    pub(crate) pending: Option<Pending>,
    /// Last accepted ambient light; `None` is "not received".
    pub(crate) last_lux: Option<Lux>,
    /// Identifier of the next command.
    pub(crate) next_command_id: CommandId,
}

impl Default for Lighting {
    /// Initial values of §4.
    fn default() -> Self {
        Self {
            confirmed_output: None,
            pending: None,
            last_lux: None,
            next_command_id: CommandId::FIRST,
        }
    }
}

/// Context of a dispatch: the decision written by the handler.
pub type Output = Option<Decision>;

#[state_machine(
    initial = "State::off()",
    state(derive(Clone, Copy, Debug, PartialEq, Eq)),
    superstate(derive(Debug))
)]
// statig passes the event and the state-local storage by reference, so the
// handler signatures cannot take these small `Copy` values by value.
#[allow(clippy::trivially_copy_pass_by_ref)]
impl Lighting {
    /// OFF: target output 0.
    #[state(superstate = "normal")]
    fn off(&mut self, event: &Event, context: &mut Output) -> Outcome<State> {
        match *event {
            Event::AckOk(id) if self.matches_pending(id) => {
                self.confirm(Brightness::OFF, context);
                Handled
            }
            _ => Super,
        }
    }

    /// MANUAL: target output is the manual brightness.
    #[state(superstate = "normal")]
    fn manual(
        &mut self,
        brightness: &Brightness,
        event: &Event,
        context: &mut Output,
    ) -> Outcome<State> {
        match *event {
            Event::AckOk(id) if self.matches_pending(id) => {
                self.confirm(*brightness, context);
                Handled
            }
            _ => Super,
        }
    }

    /// AUTO: target output is the automatic brightness.
    #[state(superstate = "normal")]
    fn auto(
        &mut self,
        brightness: &mut Brightness,
        event: &Event,
        context: &mut Output,
    ) -> Outcome<State> {
        match *event {
            Event::AckOk(id) if self.matches_pending(id) => {
                self.confirm(*brightness, context);
                Handled
            }
            // T-040: last lux := lux; auto brightness := auto(lux); CMD(auto brightness).
            Event::Sample(lux) => {
                self.last_lux = Some(lux);
                *brightness = auto_brightness(Some(lux));
                self.issue(*brightness, Reason::Ok, context);
                Handled
            }
            _ => Super,
        }
    }

    /// Rows shared by OFF, MANUAL and AUTO.
    #[superstate]
    fn normal(&mut self, event: &Event, context: &mut Output) -> Outcome<State> {
        match *event {
            // T-001, T-018, T-035.
            Event::ReqOff => {
                self.issue(Brightness::OFF, Reason::Ok, context);
                Transition(State::off())
            }
            // T-003, T-020, T-037.
            Event::ReqManual(brightness) => {
                self.issue(brightness, Reason::Ok, context);
                Transition(State::manual(brightness))
            }
            // T-004, T-021, T-038.
            Event::ReqAuto => {
                let brightness = auto_brightness(self.last_lux);
                self.issue(brightness, Reason::Ok, context);
                Transition(State::auto(brightness))
            }
            // T-006, T-023 (AUTO handles SAMPLE itself).
            Event::Sample(lux) => {
                self.last_lux = Some(lux);
                *context = Some(Decision::no_change(Reason::Ok));
                Handled
            }
            // T-007, T-024, T-041.
            Event::InputTimeout => {
                self.last_lux = None;
                self.issue(Brightness::OFF, Reason::InputTimeoutSafeOff, context);
                Transition(State::off())
            }
            // T-010, T-027, T-044 (the matching ACK_OK is handled by the leaf).
            Event::AckOk(_) => {
                *context = Some(Decision::no_change(Reason::StaleOrDuplicateAck));
                Handled
            }
            // T-012, T-029, T-046 / T-013, T-030, T-047.
            Event::AckFail(id) => self.enter_fault(id, FaultReason::ActuatorFailed, context),
            // T-015, T-032, T-049 / T-016, T-033, T-050.
            Event::AckTimeout(id) => self.enter_fault(id, FaultReason::ActuatorNoResponse, context),
            // T-017, T-034, T-051.
            Event::Reset => {
                *context = Some(Decision::no_change(Reason::NotInFault));
                Handled
            }
        }
    }

    /// FAULT: target output 0; only REQ_OFF issues a command (LGT-003.4).
    #[state(local_storage("reason: FaultReason"))]
    fn fault(&mut self, event: &Event, context: &mut Output) -> Outcome<State> {
        let reason = match *event {
            // T-052.
            Event::ReqOff => {
                self.issue(Brightness::OFF, Reason::FaultOffRequest, context);
                return Handled;
            }
            // T-054, T-055 (LGT-003.1).
            Event::ReqManual(_) | Event::ReqAuto => Reason::FaultActive,
            // T-057.
            Event::Sample(lux) => {
                self.last_lux = Some(lux);
                Reason::Ok
            }
            // T-058.
            Event::InputTimeout => {
                self.last_lux = None;
                Reason::InputTimeoutSafeOff
            }
            // T-060 / T-061.
            Event::AckOk(id) => match self.take_matching(id) {
                Some(pending) => {
                    self.confirmed_output = Some(pending.brightness);
                    Reason::AckConfirmed
                }
                None => Reason::StaleOrDuplicateAck,
            },
            // T-063 / T-064.
            Event::AckFail(id) => match self.take_matching(id) {
                Some(_) => {
                    self.confirmed_output = None;
                    Reason::FaultOffFailed
                }
                None => Reason::StaleOrDuplicateAck,
            },
            // T-066 / T-067.
            Event::AckTimeout(id) => match self.take_matching(id) {
                Some(_) => {
                    self.confirmed_output = None;
                    Reason::FaultOffNoResponse
                }
                None => Reason::StaleAckTimeout,
            },
            // T-068 / T-069 (LGT-003.2): recovery condition.
            Event::Reset => {
                if self.pending.is_none() && self.confirmed_output == Some(Brightness::OFF) {
                    *context = Some(Decision::no_change(Reason::ResetAccepted));
                    return Transition(State::off());
                }
                Reason::RecoveryConditionNotMet
            }
        };
        *context = Some(Decision::no_change(reason));
        Handled
    }
}

impl Lighting {
    /// MATCHES_PENDING (§6.3).
    fn matches_pending(&self, id: CommandId) -> bool {
        self.pending.is_some_and(|p| p.id == id)
    }

    /// Removes and returns the pending command if `id` matches it.
    fn take_matching(&mut self, id: CommandId) -> Option<Pending> {
        if self.matches_pending(id) {
            self.pending.take()
        } else {
            None
        }
    }

    /// T-009, T-026, T-043: confirmed output := pending brightness;
    /// pending := none; CMD(target output).
    fn confirm(&mut self, target: Brightness, context: &mut Output) {
        if let Some(pending) = self.pending.take() {
            self.confirmed_output = Some(pending.brightness);
        }
        self.issue(target, Reason::AckConfirmed, context);
    }

    /// Matching ACK_FAIL / ACK_TIMEOUT outside FAULT: go to FAULT, confirmed
    /// output := unknown, pending := none, CMD(0) (always OFF). Otherwise IGNORED.
    fn enter_fault(
        &mut self,
        id: CommandId,
        fault: FaultReason,
        context: &mut Output,
    ) -> Outcome<State> {
        if self.take_matching(id).is_none() {
            let reason = match fault {
                FaultReason::ActuatorFailed => Reason::StaleOrDuplicateAck,
                FaultReason::ActuatorNoResponse => Reason::StaleAckTimeout,
            };
            *context = Some(Decision::no_change(reason));
            return Handled;
        }
        self.confirmed_output = None;
        let reason = match fault {
            FaultReason::ActuatorFailed => Reason::ActuatorFailed,
            FaultReason::ActuatorNoResponse => Reason::ActuatorNoResponse,
        };
        self.issue(Brightness::OFF, reason, context);
        Transition(State::fault(fault))
    }

    /// Writes the decision with the command CMD(target) of §5.3.
    fn issue(&mut self, target: Brightness, reason: Reason, context: &mut Output) {
        let command = self.command_for(target);
        *context = Some(Decision { reason, command });
    }

    /// CMD(t) (§5.3): no new command while one is pending (rule 1) or when the
    /// confirmed output already equals the target (rule 2); otherwise issue a
    /// command with the next id and make it pending (rule 3).
    fn command_for(&mut self, target: Brightness) -> Command {
        if self.pending.is_some() || self.confirmed_output == Some(target) {
            return Command::NoChange;
        }
        let id = self.next_command_id;
        self.next_command_id = id.next();
        self.pending = Some(Pending {
            id,
            brightness: target,
        });
        if target.is_off() {
            Command::Off { id }
        } else {
            Command::Set {
                id,
                brightness: target,
            }
        }
    }
}
