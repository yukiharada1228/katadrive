//! Controller state (lighting.md §4).

use crate::values::{Brightness, CommandId, Lux};

/// Why the controller is in FAULT (lighting.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaultReason {
    /// The actuator answered a pending command with a failure.
    ActuatorFailed,
    /// The pending command reached its acknowledgement deadline.
    ActuatorNoResponse,
}

impl FaultReason {
    /// Specification name of the reason.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::ActuatorFailed => "ACTUATOR_FAILED",
            Self::ActuatorNoResponse => "ACTUATOR_NO_RESPONSE",
        }
    }
}

/// Requested mode: exactly one of four, each with its own parameter
/// (LGT-001.1, LGT-001.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mode {
    /// Off is requested. No parameter.
    Off,
    /// Manual brightness chosen by the user.
    Manual(Brightness),
    /// Automatic brightness converted from ambient light (20..=80).
    Auto(Brightness),
    /// Actuator fault detected; off is requested.
    Fault(FaultReason),
}

impl Mode {
    /// Target output of the mode (lighting.md §2): 0 for OFF and FAULT.
    #[must_use]
    pub const fn target(self) -> Brightness {
        match self {
            Self::Off | Self::Fault(_) => Brightness::OFF,
            Self::Manual(b) | Self::Auto(b) => b,
        }
    }

    /// Specification name of the mode.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Off => "OFF",
            Self::Manual(_) => "MANUAL",
            Self::Auto(_) => "AUTO",
            Self::Fault(_) => "FAULT",
        }
    }
}

/// A command that was issued and is not yet resolved (at most one).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pending {
    /// ID of the issued command.
    pub id: CommandId,
    /// Brightness the command asked for (0 for OFF).
    pub target: Brightness,
}

/// A combination of parts that the specification does not allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StateError {
    /// AUTO with a brightness outside 20..=80 (lighting.md §4).
    AutoBrightnessOutOfRange,
}

/// The controller state. Fields are private; the only constructors are
/// [`State::initial`] and the checked [`State::from_parts`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct State {
    mode: Mode,
    confirmed: Option<Brightness>,
    pending: Option<Pending>,
    last_lux: Option<Lux>,
    next_id: CommandId,
}

impl Default for State {
    fn default() -> Self {
        Self::initial()
    }
}

impl State {
    /// Initial state (lighting.md §4): OFF, confirmed output unknown, no
    /// pending command, no ambient light received, next command ID 1.
    #[must_use]
    pub const fn initial() -> Self {
        Self {
            mode: Mode::Off,
            confirmed: None,
            pending: None,
            last_lux: None,
            next_id: CommandId::FIRST,
        }
    }

    /// Builds a state from its parts (state injection for tests and the
    /// harness, e.g. golden scenario S12).
    ///
    /// # Errors
    ///
    /// [`StateError::AutoBrightnessOutOfRange`] if `mode` is AUTO with a
    /// brightness outside 20..=80.
    pub fn from_parts(
        mode: Mode,
        confirmed: Option<Brightness>,
        pending: Option<Pending>,
        last_lux: Option<Lux>,
        next_id: CommandId,
    ) -> Result<Self, StateError> {
        if let Mode::Auto(b) = mode
            && !(20..=80).contains(&b.percent())
        {
            return Err(StateError::AutoBrightnessOutOfRange);
        }
        Ok(Self {
            mode,
            confirmed,
            pending,
            last_lux,
            next_id,
        })
    }

    /// Requested mode.
    #[must_use]
    pub const fn mode(&self) -> Mode {
        self.mode
    }

    /// Confirmed output; `None` means unknown (LGT-005.1).
    #[must_use]
    pub const fn confirmed(&self) -> Option<Brightness> {
        self.confirmed
    }

    /// Pending command, if any (LGT-005.2).
    #[must_use]
    pub const fn pending(&self) -> Option<Pending> {
        self.pending
    }

    /// Last accepted ambient light; `None` means not received.
    #[must_use]
    pub const fn last_lux(&self) -> Option<Lux> {
        self.last_lux
    }

    /// ID the next issued command will get.
    #[must_use]
    pub const fn next_id(&self) -> CommandId {
        self.next_id
    }

    pub(crate) fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }

    pub(crate) fn set_confirmed(&mut self, confirmed: Option<Brightness>) {
        self.confirmed = confirmed;
    }

    pub(crate) fn take_pending(&mut self) -> Option<Pending> {
        self.pending.take()
    }

    pub(crate) fn set_last_lux(&mut self, lux: Option<Lux>) {
        self.last_lux = lux;
    }

    /// Issues a command with the next ID and records it as pending.
    pub(crate) fn issue(&mut self, target: Brightness) -> CommandId {
        let id = self.next_id;
        self.next_id = id.next();
        self.pending = Some(Pending { id, target });
        id
    }
}
