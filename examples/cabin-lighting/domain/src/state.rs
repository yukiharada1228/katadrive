//! Controller state (lighting.md §4, ADR-0008 §1).

use crate::command::PendingCommand;
use crate::mode::RequestedMode;
use crate::value::{Brightness, CommandId, Lux};

/// The controller state: a product of five parts (lighting.md §4).
///
/// The requested mode (target), the confirmed output (observation) and the
/// pending command are separate fields (LGT-005.1, ADR-0008 S-1). The fields
/// are private and there are no setters: outside this crate the only
/// constructor is [`LightingState::initial`] and the only way to change a
/// state is the decision function [`crate::decide`] (ADR-0008 S-8). The
/// crate-private `with_*` functions used by `decide` return a new value and
/// never modify the receiver. A checked constructor from parts for state
/// injection is left to E15-01 / E16-01 (ADR-0008 assumption A-3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LightingState {
    mode: RequestedMode,
    confirmed_output: Option<Brightness>,
    pending: Option<PendingCommand>,
    last_lux: Option<Lux>,
    next_command_id: CommandId,
}

impl Default for LightingState {
    fn default() -> Self {
        Self::initial()
    }
}

impl LightingState {
    /// Initial state (lighting.md §4): OFF, confirmed output unknown, no
    /// pending command, no ambient light received, next command ID 1.
    #[must_use]
    pub const fn initial() -> Self {
        Self {
            mode: RequestedMode::Off,
            confirmed_output: None,
            pending: None,
            last_lux: None,
            next_command_id: CommandId::FIRST,
        }
    }

    /// Requested mode.
    #[must_use]
    pub const fn mode(&self) -> RequestedMode {
        self.mode
    }

    /// Confirmed output; `None` means unknown (LGT-005.1).
    #[must_use]
    pub const fn confirmed_output(&self) -> Option<Brightness> {
        self.confirmed_output
    }

    /// Pending command, if any (at most one, LGT-005.2).
    #[must_use]
    pub const fn pending(&self) -> Option<PendingCommand> {
        self.pending
    }

    /// Last accepted ambient light; `None` means not received.
    #[must_use]
    pub const fn last_lux(&self) -> Option<Lux> {
        self.last_lux
    }

    /// ID the next issued command will get.
    #[must_use]
    pub const fn next_command_id(&self) -> CommandId {
        self.next_command_id
    }

    /// The same state with another requested mode (used by `decide`).
    #[must_use]
    pub(crate) const fn with_mode(self, mode: RequestedMode) -> Self {
        Self { mode, ..self }
    }

    /// The same state with another confirmed output (used by `decide`).
    #[must_use]
    pub(crate) const fn with_confirmed_output(self, confirmed_output: Option<Brightness>) -> Self {
        Self {
            confirmed_output,
            ..self
        }
    }

    /// The same state with another pending command (used by `decide`).
    #[must_use]
    pub(crate) const fn with_pending(self, pending: Option<PendingCommand>) -> Self {
        Self { pending, ..self }
    }

    /// The same state with another last ambient light (used by `decide`).
    #[must_use]
    pub(crate) const fn with_last_lux(self, last_lux: Option<Lux>) -> Self {
        Self { last_lux, ..self }
    }

    /// The same state with another next command ID (used by `decide`).
    #[must_use]
    pub(crate) const fn with_next_command_id(self, next_command_id: CommandId) -> Self {
        Self {
            next_command_id,
            ..self
        }
    }
}
