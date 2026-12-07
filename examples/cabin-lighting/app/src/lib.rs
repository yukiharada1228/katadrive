//! Skeleton crate created by E04-05 (ADR-0005 §2). Content is added by later issues.
//!
//! * [`time`]: time values in ms and their checked arithmetic for the
//!   deadline monitor (E07-03, `docs/domain/numeric-spec.md`).
#![no_std]
#![forbid(unsafe_code)]
// E07-03: numeric lints (docs/domain/numeric-spec.md §5), the same as in
// kd-lighting-domain.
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

pub mod time;
