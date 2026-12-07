//! Deadline monitor tests (lighting.md §5.4, §7.4; LGT-004.2, LGT-005.6),
//! including the boundary values 499/500 ms and 199/200 ms.

mod common;

use common::id;
use lighting_statig::deadline::MonitorError;
use lighting_statig::{DeadlineMonitor, DecisionKind, EventKind, Expired, Notification};

fn monitor() -> DeadlineMonitor {
    DeadlineMonitor::new(
        0,
        DeadlineMonitor::INPUT_DEADLINE_MS,
        DeadlineMonitor::ACK_DEADLINE_MS,
    )
}

fn note(t_ms: u64, kind: EventKind, decision: DecisionKind) -> Notification {
    Notification {
        t_ms,
        kind,
        decision,
        issued: None,
        response_to: None,
    }
}

fn tick(m: &mut DeadlineMonitor, t: u64) -> Vec<Expired> {
    m.advance(t).expect("time moves forward").iter().collect()
}

#[test]
fn lgt_004_2_input_deadline_499_no_500_yes_once() {
    let mut m = monitor();
    assert_eq!(tick(&mut m, 499), []);
    assert_eq!(tick(&mut m, 500), [Expired::InputTimeout]);
    assert_eq!(
        tick(&mut m, 10_000),
        [],
        "generated only once until a new origin"
    );
    m.notify(&note(10_100, EventKind::Sample, DecisionKind::Accepted))
        .unwrap();
    assert_eq!(tick(&mut m, 10_599), []);
    assert_eq!(tick(&mut m, 10_600), [Expired::InputTimeout]);
}

#[test]
fn lgt_004_2_error_inputs_do_not_refresh_the_origin() {
    let mut m = monitor();
    m.notify(&note(300, EventKind::Request, DecisionKind::Error))
        .unwrap();
    m.notify(&note(400, EventKind::Sample, DecisionKind::Error))
        .unwrap();
    m.notify(&note(450, EventKind::Other, DecisionKind::Accepted))
        .unwrap();
    assert_eq!(tick(&mut m, 500), [Expired::InputTimeout]);
    // REJECTED and IGNORED requests do refresh it (§5.4: anything but ERROR).
    m.notify(&note(600, EventKind::Request, DecisionKind::Rejected))
        .unwrap();
    assert_eq!(tick(&mut m, 1099), []);
    assert_eq!(tick(&mut m, 1100), [Expired::InputTimeout]);
}

#[test]
fn lgt_005_6_ack_deadline_199_no_200_yes_once() {
    let mut m = monitor();
    let mut n = note(0, EventKind::Request, DecisionKind::Accepted);
    n.issued = Some(id(1));
    m.notify(&n).unwrap();
    assert_eq!(tick(&mut m, 199), []);
    assert_eq!(tick(&mut m, 200), [Expired::AckTimeout(id(1))]);
    assert_eq!(tick(&mut m, 400), [], "not generated again");
}

#[test]
fn response_at_the_deadline_is_processed_first_and_stops_it() {
    let mut m = monitor();
    let mut n = note(0, EventKind::Request, DecisionKind::Accepted);
    n.issued = Some(id(1));
    m.notify(&n).unwrap();
    let mut ack = note(200, EventKind::Other, DecisionKind::Accepted);
    ack.response_to = Some(id(1));
    m.notify(&ack).unwrap();
    assert_eq!(tick(&mut m, 200), []);
}

#[test]
fn failure_response_stops_the_deadline_regardless_of_decision() {
    let mut m = monitor();
    let mut n = note(0, EventKind::Request, DecisionKind::Accepted);
    n.issued = Some(id(4));
    m.notify(&n).unwrap();
    let mut fail = note(50, EventKind::Other, DecisionKind::SafeSide);
    fail.response_to = Some(id(4));
    m.notify(&fail).unwrap();
    assert_eq!(tick(&mut m, 300), []);
}

#[test]
fn generated_events_are_ordered_by_deadline() {
    let mut m = monitor();
    let mut n = note(350, EventKind::Other, DecisionKind::Accepted);
    n.issued = Some(id(2));
    m.notify(&n).unwrap();
    // Input deadline 500 (origin 0) before the ack deadline 550.
    assert_eq!(
        tick(&mut m, 600),
        [Expired::InputTimeout, Expired::AckTimeout(id(2))]
    );
}

#[test]
fn time_going_backwards_is_an_input_error() {
    let mut m = monitor();
    assert_eq!(tick(&mut m, 100), []);
    assert_eq!(m.advance(99), Err(MonitorError::TimeWentBackwards));
    assert_eq!(
        m.notify(&note(50, EventKind::Request, DecisionKind::Accepted)),
        Err(MonitorError::TimeWentBackwards)
    );
}
