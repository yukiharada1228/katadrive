//! Commands to the actuator and the pending command (lighting.md §4, §5.3).

use crate::value::{Brightness, CommandId, OnBrightness};

/// Command in a decision (lighting.md §5.3, ADR-0008 §3).
///
/// SET carries an [`OnBrightness`] (1..=100), so a SET with brightness 0
/// cannot be built; switching off is always [`Command::Off`] (ADR-0008 D-6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Command {
    /// No command is issued.
    NoChange,
    /// Set the output to a brightness of 1..=100.
    Set {
        /// ID of the issued command.
        id: CommandId,
        /// Brightness to set.
        brightness: OnBrightness,
    },
    /// Switch the output off.
    Off {
        /// ID of the issued command.
        id: CommandId,
    },
}

impl Command {
    /// ID of the issued command; `None` for [`Command::NoChange`]. This is
    /// what the deadline monitor receives (lighting.md §7.4).
    #[must_use]
    pub const fn id(self) -> Option<CommandId> {
        match self {
            Self::NoChange => None,
            Self::Set { id, .. } | Self::Off { id } => Some(id),
        }
    }
}

/// A command that was issued and is not yet resolved (lighting.md §4).
///
/// The state holds at most one (`Option<PendingCommand>`, ADR-0008 S-3). It
/// keeps the target brightness so that a matching success acknowledgement
/// can update the confirmed output (S-4). The target is 0 for an OFF command.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PendingCommand {
    id: CommandId,
    brightness: Brightness,
}

impl PendingCommand {
    /// A pending command with its ID and target brightness.
    #[must_use]
    pub const fn new(id: CommandId, brightness: Brightness) -> Self {
        Self { id, brightness }
    }

    /// ID of the issued command.
    #[must_use]
    pub const fn id(self) -> CommandId {
        self.id
    }

    /// Brightness the command asked for (0 for OFF).
    #[must_use]
    pub const fn brightness(self) -> Brightness {
        self.brightness
    }
}
