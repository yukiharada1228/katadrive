//! Deadline monitor tests (lighting.md §5.4, §7.4).
//!
//! Test layers: boundary (499/500 ms, 199/200 ms) and unit. Requirement
//! IDs: LGT-004.2, LGT-005.6, LGT-005.4.

mod common;

use baseline_b::{DeadlineMonitor, DecisionKind, EventType, Expired, MonitorError, Notification};
use common::id;

fn note(
    event: EventType,
    decision: DecisionKind,
    issued: Option<u32>,
    ack: Option<u32>,
) -> Notification {
    Notification {
        event,
        event_command_id: ack,
        decision,
        issued: issued.map(id),
    }
}

fn ticked(m: &mut DeadlineMonitor, t: u64) -> Vec<Expired> {
    m.tick(t)
        .expect("time does not go backwards")
        .iter()
        .collect()
}

/// LGT-004.2: INPUT_TIMEOUT at 500 ms, not at 499 ms, and only once.
#[test]
fn lgt_004_2_input_deadline_boundary_and_once() {
    let mut m = DeadlineMonitor::new(0);
    assert!(ticked(&mut m, 499).is_empty());
    assert_eq!(ticked(&mut m, 500), [Expired::InputTimeout]);
    assert!(ticked(&mut m, 10_000).is_empty(), "not generated again");
}

/// LGT-004.2: an ERROR request or sample does not restart the input
/// deadline; REJECTED does.
#[test]
fn lgt_004_2_error_does_not_restart_input_deadline() {
    let mut m = DeadlineMonitor::new(0);
    m.notify(
        300,
        note(EventType::ReqManual, DecisionKind::Error, None, None),
    )
    .unwrap();
    m.notify(
        400,
        note(EventType::Sample, DecisionKind::Error, None, None),
    )
    .unwrap();
    assert_eq!(ticked(&mut m, 500), [Expired::InputTimeout]);
    m.notify(
        600,
        note(EventType::ReqAuto, DecisionKind::Rejected, None, None),
    )
    .unwrap();
    assert!(ticked(&mut m, 1099).is_empty());
    assert_eq!(ticked(&mut m, 1100), [Expired::InputTimeout]);
}

/// LGT-004.2: events of kind OTHER do not restart the input deadline.
#[test]
fn lgt_004_2_other_events_do_not_restart_input_deadline() {
    let mut m = DeadlineMonitor::new(0);
    m.notify(
        100,
        note(EventType::Reset, DecisionKind::Ignored, None, None),
    )
    .unwrap();
    m.notify(
        200,
        note(EventType::AckOk, DecisionKind::Ignored, None, Some(9)),
    )
    .unwrap();
    assert_eq!(ticked(&mut m, 500), [Expired::InputTimeout]);
}

/// LGT-005.6: ACK_TIMEOUT 200 ms after the command, not at 199 ms; an
/// acknowledgement at exactly 200 ms (given before the tick) stops it.
#[test]
fn lgt_005_6_ack_deadline_boundary() {
    let mut m = DeadlineMonitor::new(0);
    m.notify(
        0,
        note(EventType::ReqManual, DecisionKind::Accepted, Some(1), None),
    )
    .unwrap();
    assert!(ticked(&mut m, 199).is_empty());
    m.notify(
        200,
        note(EventType::AckOk, DecisionKind::Accepted, None, Some(1)),
    )
    .unwrap();
    assert!(ticked(&mut m, 200).is_empty());

    m.notify(
        300,
        note(EventType::ReqManual, DecisionKind::Accepted, Some(2), None),
    )
    .unwrap();
    assert!(ticked(&mut m, 499).is_empty());
    assert_eq!(ticked(&mut m, 500), [Expired::AckTimeout(id(2))]);
    assert!(ticked(&mut m, 700).is_empty(), "not generated again");
}

/// LGT-005.4: ACK_FAIL stops the acknowledgement deadline whatever the
/// decision kind.
#[test]
fn lgt_005_4_ack_fail_stops_deadline() {
    let mut m = DeadlineMonitor::new(0);
    m.notify(
        0,
        note(EventType::ReqOff, DecisionKind::Accepted, Some(4), None),
    )
    .unwrap();
    m.notify(
        50,
        note(EventType::AckFail, DecisionKind::SafeSide, None, Some(4)),
    )
    .unwrap();
    assert!(ticked(&mut m, 400).is_empty());
}

/// Both deadlines in one tick come out in deadline order.
#[test]
fn generated_in_deadline_order() {
    let mut m = DeadlineMonitor::new(0);
    m.notify(
        0,
        note(EventType::Sample, DecisionKind::Accepted, None, None),
    )
    .unwrap();
    // ACK deadline at 300 ms, input deadline at 500 ms.
    m.notify(
        100,
        note(EventType::AckOk, DecisionKind::Accepted, Some(7), Some(6)),
    )
    .unwrap();
    assert_eq!(
        ticked(&mut m, 1000),
        [Expired::AckTimeout(id(7)), Expired::InputTimeout]
    );
}

/// lighting.md §5.2: time going backwards is an input error and generates
/// nothing.
#[test]
fn time_going_backwards_is_rejected() {
    let mut m = DeadlineMonitor::new(100);
    assert_eq!(
        m.tick(99).map(|g| g.len()),
        Err(MonitorError::TimeWentBackwards)
    );
    assert_eq!(
        m.notify(
            50,
            note(EventType::Sample, DecisionKind::Accepted, None, None)
        ),
        Err(MonitorError::TimeWentBackwards)
    );
    assert_eq!(ticked(&mut m, 600), [Expired::InputTimeout]);
}
