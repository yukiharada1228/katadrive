//! A thin wrapper that turns the statig state machine into
//! "one input in, one decision out" (lighting.md §3, §5.5).
//!
//! statig's `handle` returns nothing and keeps the state split between the
//! `State` enum (request mode) and the shared storage. The wrapper
//! - rejects out-of-range values with ERROR before dispatch (state unchanged),
//! - reads the decision from the context after dispatch, and
//! - exposes the whole state as a [`Snapshot`] (for tests and the adapter) and
//!   builds a machine from a snapshot (state injection, golden scenario S12).

use statig::prelude::*;

use crate::machine::{Lighting, Output, State};
use crate::model::{Decision, Event, FaultReason, Input, Pending};
use crate::values::{Brightness, CommandId, Lux};

/// Request mode with its parameter (§4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// OFF (no parameter).
    Off,
    /// MANUAL with the manual brightness.
    Manual(Brightness),
    /// AUTO with the automatic brightness.
    Auto(Brightness),
    /// FAULT with the fault reason.
    Fault(FaultReason),
}

/// The complete state of the lighting control (§4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// Request mode.
    pub mode: Mode,
    /// Confirmed output; `None` is "unknown".
    pub confirmed_output: Option<Brightness>,
    /// Pending command; `None` is "none".
    pub pending: Option<Pending>,
    /// Last ambient light; `None` is "not received".
    pub last_lux: Option<Lux>,
    /// Next command id.
    pub next_command_id: CommandId,
}

impl Snapshot {
    /// The initial state of §4.
    pub const INITIAL: Self = Self {
        mode: Mode::Off,
        confirmed_output: None,
        pending: None,
        last_lux: None,
        next_command_id: CommandId::FIRST,
    };
}

/// The lighting control: a statig state machine plus the wrapper.
#[derive(Clone)]
pub struct Controller {
    machine: InitializedStateMachine<Lighting>,
}

impl Default for Controller {
    fn default() -> Self {
        Self::new()
    }
}

impl Controller {
    /// A controller in the initial state of §4.
    #[must_use]
    pub fn new() -> Self {
        let machine = Lighting::default()
            .uninitialized_state_machine()
            .init_with_context(&mut None);
        Self { machine }
    }

    /// A controller that starts from `snapshot` (state injection).
    ///
    /// Uses statig's `UninitializedStateMachine::{inner_mut, state_mut}`,
    /// which may change the state only before `init`.
    #[must_use]
    pub fn from_snapshot(snapshot: &Snapshot) -> Self {
        let mut machine = Lighting::default().uninitialized_state_machine();
        *machine.inner_mut() = Lighting {
            confirmed_output: snapshot.confirmed_output,
            pending: snapshot.pending,
            last_lux: snapshot.last_lux,
            next_command_id: snapshot.next_command_id,
        };
        // The generated constructors (`State::off()`, ...) are private like the
        // handlers, so the variants are built directly.
        *machine.state_mut() = match snapshot.mode {
            Mode::Off => State::Off {},
            Mode::Manual(brightness) => State::Manual { brightness },
            Mode::Auto(brightness) => State::Auto { brightness },
            Mode::Fault(reason) => State::Fault { reason },
        };
        Self {
            machine: machine.init_with_context(&mut None),
        }
    }

    /// Decides one input and updates the state (§5.5).
    ///
    /// # Panics
    ///
    /// Only if a state handler left the decision unset, which would be a bug
    /// in [`crate::machine`]: every event is handled by a leaf state, by
    /// `normal` or by `fault`.
    pub fn handle(&mut self, input: Input) -> Decision {
        let event = match Event::try_from(input) {
            Ok(event) => event,
            // T-002, T-005, T-008, ...: ERROR in every state, nothing changes.
            Err(reason) => return Decision::no_change(reason),
        };
        let mut output: Output = None;
        self.machine.handle_with_context(&event, &mut output);
        output.expect("every event is handled by a state or superstate")
    }

    /// The current state.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        let shared: &Lighting = self.machine.inner();
        let mode = match *self.machine.state() {
            State::Off {} => Mode::Off,
            State::Manual { brightness } => Mode::Manual(brightness),
            State::Auto { brightness } => Mode::Auto(brightness),
            State::Fault { reason } => Mode::Fault(reason),
        };
        Snapshot {
            mode,
            confirmed_output: shared.confirmed_output,
            pending: shared.pending,
            last_lux: shared.last_lux,
            next_command_id: shared.next_command_id,
        }
    }
}
