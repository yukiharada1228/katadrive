//! Application layer of the KataDrive cabin-lighting example.
//!
//! Issue E08-03 adds [`procedure`]: the start-up procedure of the lighting
//! control (not configured -> configured -> running) written with the
//! typestate pattern, as decided by ADR-0008 §6 (row TS-1). Requirement IDs:
//! CORE-03, VFY-01 (hypothesis H2).
//!
//! Only the static order of the start-up steps is expressed in types. Dynamic
//! events (requests, samples, acknowledgements, expiries) stay values of the
//! sum type `LightingEvent` and are decided by exhaustive `match` in the
//! domain (ADR-0008 §3, rows NT-1 to NT-4 of §6).
//!
//! Event handling with output ports (E09-02) and the deadline monitor are
//! added by later issues.
//!
//! This is research code for a comparison experiment. It is not a vehicle
//! function and makes no safety claim.
#![no_std]
#![forbid(unsafe_code)]

pub mod procedure;

pub use procedure::{
    Configured, DeadlineConfig, DeadlineConfigError, LightingProcedure, Running, Unconfigured,
};
