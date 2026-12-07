//! Tests of the run-time-check variant of the start-up procedure (E08-03,
//! comparison with the typestate version; see the crate README §5).
//!
//! The four operations of ADR-0008 TS-1 that the typestate version rejects at
//! compile time (`tests/compile_fail/`) are rejected here at run time, and
//! only on the paths that a test executes.

#[path = "runtime_check_variant/procedure.rs"]
mod procedure;

use kd_lighting_app::DeadlineConfig;
use kd_lighting_domain::{LightingEvent, LightingState};
use procedure::{CheckedProcedure, SequenceError};

fn stub(s: &LightingState, _: LightingEvent) -> (LightingState, ()) {
    (*s, ())
}

#[test]
fn valid_sequence_runs() {
    let mut p = CheckedProcedure::new();
    p.configure(DeadlineConfig::SPEC).unwrap();
    assert_eq!(p.config(), Ok(DeadlineConfig::SPEC));
    p.start(1_234).unwrap();
    assert_eq!(p.started_at_ms(), Ok(1_234));
    assert_eq!(p.handle(LightingEvent::ReqOff, stub), Ok(()));
    assert_eq!(p.state(), Ok(&LightingState::initial()));
}

#[test]
fn f1_event_before_configuration_is_an_error() {
    let mut p = CheckedProcedure::new();
    assert_eq!(
        p.handle(LightingEvent::ReqOff, stub),
        Err(SequenceError::NotConfigured)
    );
    assert_eq!(p.start(0), Err(SequenceError::NotConfigured));
    assert_eq!(p.state(), Err(SequenceError::NotConfigured));
    assert_eq!(p.config(), Err(SequenceError::NotConfigured));
}

#[test]
fn f2_event_before_start_is_an_error() {
    let mut p = CheckedProcedure::new();
    p.configure(DeadlineConfig::SPEC).unwrap();
    assert_eq!(
        p.handle(LightingEvent::ReqOff, stub),
        Err(SequenceError::NotStarted)
    );
    assert_eq!(p.started_at_ms(), Err(SequenceError::NotStarted));
}

#[test]
fn f3_second_configuration_is_an_error() {
    let mut p = CheckedProcedure::new();
    p.configure(DeadlineConfig::SPEC).unwrap();
    assert_eq!(
        p.configure(DeadlineConfig::SPEC),
        Err(SequenceError::AlreadyConfigured)
    );
    p.start(0).unwrap();
    assert_eq!(
        p.configure(DeadlineConfig::SPEC),
        Err(SequenceError::AlreadyConfigured)
    );
}

#[test]
fn f4_second_start_is_an_error_and_keeps_the_first_start_time() {
    let mut p = CheckedProcedure::new();
    p.configure(DeadlineConfig::SPEC).unwrap();
    p.start(10).unwrap();
    assert_eq!(p.start(20), Err(SequenceError::AlreadyStarted));
    assert_eq!(p.started_at_ms(), Ok(10));
}
