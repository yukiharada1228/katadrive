//! Requested mode (lighting.md §4, LGT-001).

use crate::value::{AutoBrightness, Brightness};

/// Why the controller is in FAULT (lighting.md §4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FaultReason {
    /// The actuator answered the pending command with a failure.
    ActuatorFailed,
    /// The pending command reached its acknowledgement deadline.
    ActuatorNoResponse,
}

/// Requested mode: exactly one of four, each with its own parameter
/// (LGT-001.1, LGT-001.2).
///
/// The mode is a target, not the physical output (ADR-0008 S-1). The
/// parameter types make the following combinations unrepresentable: OFF with
/// a parameter, MANUAL without a brightness, AUTO with a brightness outside
/// 20..=80, and FAULT without a reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RequestedMode {
    /// Off is requested. No parameter.
    Off,
    /// Manual brightness chosen by the user (0..=100).
    Manual(Brightness),
    /// Automatic brightness converted from ambient light (20..=80).
    Auto(AutoBrightness),
    /// Actuator fault detected; off is requested.
    Fault(FaultReason),
}

impl RequestedMode {
    /// Target output of the mode (lighting.md §2): 0 for OFF and FAULT.
    #[must_use]
    pub const fn target_output(self) -> Brightness {
        match self {
            Self::Off | Self::Fault(_) => Brightness::OFF,
            Self::Manual(b) => b,
            Self::Auto(a) => a.brightness(),
        }
    }
}
