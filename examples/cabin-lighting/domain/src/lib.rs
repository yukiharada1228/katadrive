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
//!
//! Numeric rules (E07-03, CORE-05): `docs/domain/numeric-spec.md` lists every
//! arithmetic operation and integer conversion of this crate with its
//! overflow policy (ID `NUM-xx`, written as a comment at the operation). The
//! lints below reject `as` casts, floating point and unchecked integer
//! operators in the library. A lint can only be silenced with
//! `#[expect(..., reason = "...")]`, and `scripts/domain/check_numeric_spec.py`
//! requires a `NUM-xx` tag next to it.
#![no_std]
#![forbid(unsafe_code)]
// E07-03: numeric lints (docs/domain/numeric-spec.md §5). `forbid` cannot be
// overridden; `deny` can only be overridden by a tagged `#[expect]`.
#![forbid(
    clippy::as_conversions,
    clippy::cast_lossless,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::float_arithmetic,
    clippy::allow_attributes,
    clippy::allow_attributes_without_reason
)]
#![deny(clippy::arithmetic_side_effects, clippy::integer_division)]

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
