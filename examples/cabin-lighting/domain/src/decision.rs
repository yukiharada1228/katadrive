//! The decision returned by [`crate::decide`] (lighting.md §5.5, ADR-0008 §3).
//!
//! A decision is a sum type with one variant per decision kind (ADR-0008
//! D-1). Only ACCEPTED and SAFE_SIDE carry a next state and a command;
//! REJECTED, IGNORED and ERROR carry only their reason, so they cannot change
//! the state or issue a command (LGT-004.4). Each kind has its own reason
//! type, so a kind and a reason of another kind cannot be combined (D-2).
//!
//! For comparison and recording (golden oracle, deadline monitor contract
//! §7.4, C ABI) the flat view is available through [`Decision::kind`],
//! [`Decision::reason`], [`Decision::command`] and [`Decision::next_state`]
//! (D-3).

use crate::command::Command;
use crate::state::LightingState;

/// Reason codes of ACCEPTED decisions (lighting.md §5.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcceptedReason {
    /// OK: normal acceptance.
    Ok,
    /// ACK_CONFIRMED: success of the pending command confirmed.
    AckConfirmed,
    /// FAULT_OFF_REQUEST: off request accepted in FAULT.
    FaultOffRequest,
    /// RESET_ACCEPTED: reset accepted, the recovery condition holds.
    ResetAccepted,
}

/// Reason codes of SAFE_SIDE decisions (lighting.md §5.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SafeSideReason {
    /// INPUT_TIMEOUT_SAFE_OFF: input deadline expired, off is targeted.
    InputTimeoutSafeOff,
    /// ACTUATOR_FAILED: failure acknowledgement of the pending command.
    ActuatorFailed,
    /// ACTUATOR_NO_RESPONSE: acknowledgement deadline of the pending command
    /// expired.
    ActuatorNoResponse,
    /// FAULT_OFF_FAILED: the OFF command in FAULT failed. No retry.
    FaultOffFailed,
    /// FAULT_OFF_NO_RESPONSE: the OFF command in FAULT got no response. No
    /// retry.
    FaultOffNoResponse,
}

/// Reason codes of REJECTED decisions (lighting.md §5.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RejectedReason {
    /// FAULT_ACTIVE: lighting request rejected in FAULT (LGT-003.1).
    FaultActive,
    /// RECOVERY_CONDITION_NOT_MET: reset rejected (LGT-003.2).
    RecoveryConditionNotMet,
}

/// Reason codes of IGNORED decisions (lighting.md §5.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IgnoredReason {
    /// NOT_IN_FAULT: reset outside FAULT is not needed.
    NotInFault,
    /// STALE_OR_DUPLICATE_ACK: acknowledgement that does not match the
    /// pending command.
    StaleOrDuplicateAck,
    /// STALE_ACK_TIMEOUT: acknowledgement deadline that does not match the
    /// pending command.
    StaleAckTimeout,
}

/// Reason codes of ERROR decisions: the event value is outside the
/// specification (lighting.md §5.2, §5.5). This is the explicit error of
/// CORE-03; it is never used for a safe-side decision (ADR-0008 §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum InputError {
    /// INVALID_BRIGHTNESS: requested brightness outside 0..=100.
    InvalidBrightness,
    /// INVALID_SAMPLE: illuminance outside 0..=100000.
    InvalidSample,
    /// INVALID_COMMAND_ID: command ID outside 1..=65535.
    InvalidCommandId,
}

/// The decision for one event (lighting.md §5.5, ADR-0008 §3).
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decision {
    /// ACCEPTED: processed by the normal rules.
    Accepted {
        /// State after the event.
        next: LightingState,
        /// Command to send ([`Command::NoChange`] if none).
        command: Command,
        /// Reason code.
        reason: AcceptedReason,
    },
    /// SAFE_SIDE: deadline expiry or actuator failure detected; off is
    /// targeted. A normal decision, not an error.
    SafeSide {
        /// State after the event.
        next: LightingState,
        /// Command to send ([`Command::NoChange`] if none).
        command: Command,
        /// Reason code.
        reason: SafeSideReason,
    },
    /// REJECTED: valid value, not allowed in the current state. The state is
    /// kept and no command is issued.
    Rejected(RejectedReason),
    /// IGNORED: duplicate, late or unnecessary event. The state is kept and
    /// no command is issued.
    Ignored(IgnoredReason),
    /// ERROR: the event value is outside the specification. The state is
    /// kept and no command is issued.
    Error(InputError),
}

/// Kind of a decision (lighting.md §5.5), the flat view of [`Decision`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DecisionKind {
    /// ACCEPTED
    Accepted,
    /// SAFE_SIDE
    SafeSide,
    /// REJECTED
    Rejected,
    /// IGNORED
    Ignored,
    /// ERROR
    Error,
}

/// Any of the 17 reason codes (lighting.md §5.5), the flat view of the
/// per-kind reason types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Reason {
    /// Reason of an ACCEPTED decision.
    Accepted(AcceptedReason),
    /// Reason of a SAFE_SIDE decision.
    SafeSide(SafeSideReason),
    /// Reason of a REJECTED decision.
    Rejected(RejectedReason),
    /// Reason of an IGNORED decision.
    Ignored(IgnoredReason),
    /// Reason of an ERROR decision.
    Error(InputError),
}

impl Decision {
    /// Kind of the decision.
    #[must_use]
    pub const fn kind(&self) -> DecisionKind {
        match self {
            Self::Accepted { .. } => DecisionKind::Accepted,
            Self::SafeSide { .. } => DecisionKind::SafeSide,
            Self::Rejected(_) => DecisionKind::Rejected,
            Self::Ignored(_) => DecisionKind::Ignored,
            Self::Error(_) => DecisionKind::Error,
        }
    }

    /// Reason code of the decision.
    #[must_use]
    pub const fn reason(&self) -> Reason {
        match *self {
            Self::Accepted { reason, .. } => Reason::Accepted(reason),
            Self::SafeSide { reason, .. } => Reason::SafeSide(reason),
            Self::Rejected(r) => Reason::Rejected(r),
            Self::Ignored(r) => Reason::Ignored(r),
            Self::Error(e) => Reason::Error(e),
        }
    }

    /// Command to send: [`Command::NoChange`] for REJECTED, IGNORED and
    /// ERROR.
    #[must_use]
    pub const fn command(&self) -> Command {
        match *self {
            Self::Accepted { command, .. } | Self::SafeSide { command, .. } => command,
            Self::Rejected(_) | Self::Ignored(_) | Self::Error(_) => Command::NoChange,
        }
    }

    /// State after the event. For REJECTED, IGNORED and ERROR this is
    /// `current`, the state the decision was made from (ADR-0008 D-3).
    #[must_use]
    pub const fn next_state(&self, current: &LightingState) -> LightingState {
        match *self {
            Self::Accepted { next, .. } | Self::SafeSide { next, .. } => next,
            Self::Rejected(_) | Self::Ignored(_) | Self::Error(_) => *current,
        }
    }
}

impl DecisionKind {
    /// Specification name (lighting.md §5.5).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Accepted => "ACCEPTED",
            Self::SafeSide => "SAFE_SIDE",
            Self::Rejected => "REJECTED",
            Self::Ignored => "IGNORED",
            Self::Error => "ERROR",
        }
    }
}

impl Reason {
    /// Kind of decision this reason belongs to.
    #[must_use]
    pub const fn kind(self) -> DecisionKind {
        match self {
            Self::Accepted(_) => DecisionKind::Accepted,
            Self::SafeSide(_) => DecisionKind::SafeSide,
            Self::Rejected(_) => DecisionKind::Rejected,
            Self::Ignored(_) => DecisionKind::Ignored,
            Self::Error(_) => DecisionKind::Error,
        }
    }

    /// Specification name of the reason code (lighting.md §5.5).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Accepted(AcceptedReason::Ok) => "OK",
            Self::Accepted(AcceptedReason::AckConfirmed) => "ACK_CONFIRMED",
            Self::Accepted(AcceptedReason::FaultOffRequest) => "FAULT_OFF_REQUEST",
            Self::Accepted(AcceptedReason::ResetAccepted) => "RESET_ACCEPTED",
            Self::SafeSide(SafeSideReason::InputTimeoutSafeOff) => "INPUT_TIMEOUT_SAFE_OFF",
            Self::SafeSide(SafeSideReason::ActuatorFailed) => "ACTUATOR_FAILED",
            Self::SafeSide(SafeSideReason::ActuatorNoResponse) => "ACTUATOR_NO_RESPONSE",
            Self::SafeSide(SafeSideReason::FaultOffFailed) => "FAULT_OFF_FAILED",
            Self::SafeSide(SafeSideReason::FaultOffNoResponse) => "FAULT_OFF_NO_RESPONSE",
            Self::Rejected(RejectedReason::FaultActive) => "FAULT_ACTIVE",
            Self::Rejected(RejectedReason::RecoveryConditionNotMet) => "RECOVERY_CONDITION_NOT_MET",
            Self::Ignored(IgnoredReason::NotInFault) => "NOT_IN_FAULT",
            Self::Ignored(IgnoredReason::StaleOrDuplicateAck) => "STALE_OR_DUPLICATE_ACK",
            Self::Ignored(IgnoredReason::StaleAckTimeout) => "STALE_ACK_TIMEOUT",
            Self::Error(InputError::InvalidBrightness) => "INVALID_BRIGHTNESS",
            Self::Error(InputError::InvalidSample) => "INVALID_SAMPLE",
            Self::Error(InputError::InvalidCommandId) => "INVALID_COMMAND_ID",
        }
    }
}
