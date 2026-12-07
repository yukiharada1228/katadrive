//! Baseline B of the KataDrive cabin-lighting example: ordinary Rust.
//!
//! Issue E05-03 (requirement IDs EXP-01, LGT-001..LGT-005). The behaviour is
//! defined only by `docs/requirements/lighting.md` (v1) and
//! `docs/requirements/lighting-transitions.csv`. This crate uses only the
//! language and `core`: enums, newtypes with `TryFrom`, exhaustive `match`,
//! and plain functions. It has no dependencies, is `no_std` and does not use
//! `alloc`.
//!
//! * [`values`]: the checked numbers (brightness, lux, command ID).
//! * [`state`]: the controller state (requested mode, confirmed output,
//!   pending command, last ambient light, next command ID).
//! * [`decision`]: the pure decision function [`decide`] (one event in, one
//!   decision and the next state out).
//! * [`deadline`]: the deadline monitor (input and acknowledgement deadlines
//!   on an explicitly given clock).
//!
//! This is research code for a comparison experiment. It is not a vehicle
//! function and makes no safety claim.
//!
//! Invalid states cannot be built from outside the crate. For example a
//! brightness above 100 has no value of type [`Brightness`]:
//!
//! ```compile_fail
//! // LGT-002.1: the field is private, so 101 cannot be smuggled in.
//! let b = baseline_b::Brightness(101);
//! ```
//!
//! and MANUAL always carries its brightness (LGT-001.2):
//!
//! ```compile_fail
//! let m = baseline_b::Mode::Manual;
//! let _: baseline_b::Mode = m;
//! ```
//!
//! and a state can only be built through the checked constructors, not as a
//! struct literal (for example AUTO with brightness 90, outside 20..=80):
//!
//! ```compile_fail
//! use baseline_b::{Brightness, CommandId, Mode, State};
//! let s = State {
//!     mode: Mode::Auto(Brightness::try_from(90).unwrap()),
//!     confirmed: None,
//!     pending: None,
//!     last_lux: None,
//!     next_id: CommandId::FIRST,
//! };
//! ```
#![no_std]

pub mod deadline;
pub mod decision;
pub mod state;
pub mod values;

pub use deadline::{DeadlineMonitor, Expired, Generated, InputKind, MonitorError, Notification};
pub use decision::{Command, Decision, DecisionKind, Event, EventType, Reason, decide};
pub use state::{FaultReason, Mode, Pending, State, StateError};
pub use values::{Brightness, CommandId, Lux, OutOfRange};
