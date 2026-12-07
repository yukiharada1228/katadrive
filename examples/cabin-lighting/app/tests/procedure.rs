//! Behaviour of the typestate start-up procedure (E08-03; CORE-03, VFY-01).

use kd_lighting_app::{DeadlineConfig, DeadlineConfigError, LightingProcedure};
use kd_lighting_domain::{LightingEvent, LightingState};

#[test]
fn spec_deadlines_are_500_and_200_ms() {
    assert_eq!(DeadlineConfig::SPEC.input_ms(), 500);
    assert_eq!(DeadlineConfig::SPEC.ack_ms(), 200);
    assert_eq!(DeadlineConfig::try_new(500, 200), Ok(DeadlineConfig::SPEC));
}

#[test]
fn zero_deadlines_are_rejected_and_one_is_accepted() {
    assert_eq!(
        DeadlineConfig::try_new(0, 200),
        Err(DeadlineConfigError::ZeroInputDeadline)
    );
    assert_eq!(
        DeadlineConfig::try_new(500, 0),
        Err(DeadlineConfigError::ZeroAckDeadline)
    );
    assert_eq!(
        DeadlineConfig::try_new(0, 0),
        Err(DeadlineConfigError::ZeroInputDeadline)
    );
    let min = DeadlineConfig::try_new(1, 1).unwrap();
    assert_eq!((min.input_ms(), min.ack_ms()), (1, 1));
    let max = DeadlineConfig::try_new(u32::MAX, u32::MAX).unwrap();
    assert_eq!((max.input_ms(), max.ack_ms()), (u32::MAX, u32::MAX));
}

#[test]
fn configure_then_start_keeps_config_and_start_time() {
    let config = DeadlineConfig::try_new(400, 150).unwrap();
    let configured = LightingProcedure::default().configure(config);
    assert_eq!(configured.config(), config);
    let running = configured.start(1_234);
    assert_eq!(running.config(), config);
    assert_eq!(running.started_at_ms(), 1_234);
    assert_eq!(*running.state(), LightingState::initial());
}

#[test]
fn start_time_bounds_are_kept_as_given() {
    for t in [0, 1, u64::MAX] {
        let running = LightingProcedure::new()
            .configure(DeadlineConfig::SPEC)
            .start(t);
        assert_eq!(running.started_at_ms(), t);
    }
}

#[test]
fn handle_passes_state_and_event_and_stores_next_state() {
    let mut running = LightingProcedure::new()
        .configure(DeadlineConfig::SPEC)
        .start(0);
    let mut seen = Vec::new();
    for event in [
        LightingEvent::ReqOff,
        LightingEvent::Sample { lux: 100_001 },
        LightingEvent::AckOk { command_id: 0 },
    ] {
        let out = running.handle(event, |s, e| {
            seen.push((*s, e));
            (*s, e)
        });
        assert_eq!(out, event);
    }
    assert_eq!(seen.len(), 3);
    assert!(seen.iter().all(|(s, _)| *s == LightingState::initial()));
    // The stub returns the state unchanged; the start time is not moved by
    // handling (the deadline monitor owns later origins, lighting.md §7.4).
    assert_eq!(running.started_at_ms(), 0);
}
