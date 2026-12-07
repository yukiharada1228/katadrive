//! Domain types of the KataDrive cabin-lighting example (Issue E07-02).
//!
//! Requirement IDs: CORE-02, LGT-001, LGT-002 (hypothesis H2). The behaviour
//! is defined by `docs/requirements/lighting.md` (v1); the structure follows
//! ADR-0008 (`docs/adr/0008-state-model.md`) and the names follow the
//! ubiquitous language (`docs/domain/lighting-ubiquitous-language.md`).
//!
//! * [`value`]: checked values. Each is a newtype with a private field that
//!   can only be built through `TryFrom`, which rejects out-of-range input
//!   instead of rounding or saturating it (LGT-002).
//! * [`mode`]: the requested mode, a sum type of exactly four variants, each
//!   with its own parameter type (LGT-001).
//! * [`event`]: input events. Values are raw integers on purpose: rejecting
//!   out-of-range values is a decision of the lighting control (ADR-0008 E-1).
//! * [`command`]: commands to the actuator and the pending command.
//! * [`state`]: the controller state, a product type with private fields.
//!
//! The transition function (`decide`) is not part of this issue (E08-02).
//! Only ordinary Rust is used: enums, structs, newtypes with `TryFrom` and
//! `#[derive]` of standard traits (ADR-0005 §8.2, baseline line B).
//!
//! This is research code for a comparison experiment. It is not a vehicle
//! function and makes no safety claim.
#![no_std]
#![forbid(unsafe_code)]

pub mod command;
pub mod event;
pub mod mode;
pub mod state;
pub mod value;

pub use command::{Command, PendingCommand};
pub use event::LightingEvent;
pub use mode::{FaultReason, RequestedMode};
pub use state::LightingState;
pub use value::{AutoBrightness, Brightness, CommandId, Lux, OnBrightness, OutOfRange};
