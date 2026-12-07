//! Scenario tests on a virtual clock: the decision function and the
//! deadline monitor wired together as §7.4 describes (the monitor receives
//! each decision's kind and issued command ID; expired deadlines are fed back
//! as events).
//!
//! Test layer: scenario (unit-level composition, no I/O). Requirement IDs:
//! LGT-004.1, LGT-004.3, LGT-005.6, LGT-003.4.

mod common;

use baseline_b::{
    Command, DeadlineMonitor, Decision, DecisionKind, Event, Expired, FaultReason, Mode,
    Notification, State, decide,
};

/// The composition used by these tests (a stand-in for an application
/// layer; not part of the library).
struct Loop {
    state: State,
    monitor: DeadlineMonitor,
    log: Vec<(u64, Event, Decision)>,
}

impl Loop {
    fn new() -> Self {
        Self {
            state: State::initial(),
            monitor: DeadlineMonitor::new(0),
            log: Vec::new(),
        }
    }

    fn input(&mut self, t: u64, event: Event) -> Decision {
        let d = decide(&self.state, event);
        self.state = d.next;
        let event_command_id = match event {
            Event::AckOk(n) | Event::AckFail(n) | Event::AckTimeout(n) => Some(n),
            _ => None,
        };
        self.monitor
            .notify(
                t,
                Notification {
                    event: event.event_type(),
                    event_command_id,
                    decision: d.kind,
                    issued: d.command.id(),
                },
            )
            .expect("monotonic time, one pending ack");
        self.log.push((t, event, d));
        d
    }

    /// Advances the clock in 1 ms steps, feeding expired deadlines back.
    fn advance_to(&mut self, until: u64, from: u64) {
        for t in from..=until {
            let generated: Vec<Expired> = self.monitor.tick(t).expect("monotonic").iter().collect();
            for e in generated {
                let event = match e {
                    Expired::InputTimeout => Event::InputTimeout,
                    Expired::AckTimeout(id) => Event::AckTimeout(u32::from(id.get())),
                };
                self.input(t, event);
            }
        }
    }

    fn issued(&self) -> Vec<(u64, Command)> {
        self.log
            .iter()
            .filter(|(_, _, d)| d.command != Command::NoChange)
            .map(|(t, _, d)| (*t, d.command))
            .collect()
    }
}

/// LGT-005.6: AUTO with the illuminance changing every 100 ms and an
/// actuator that never answers. The first command is not replaced, and
/// 200 ms after it was issued the controller is in FAULT and has issued OFF.
#[test]
fn lgt_005_6_no_response_reaches_fault_despite_changing_input() {
    let mut l = Loop::new();
    l.input(0, Event::Sample(100));
    let first = l.input(0, Event::ReqAuto);
    let Command::Set { id: first_id, .. } = first.command else {
        panic!("REQ_AUTO issues SET, got {:?}", first.command);
    };
    let mut t = 0;
    for lx in [300, 500, 700, 900] {
        l.advance_to(t + 100, t + 1);
        t += 100;
        if matches!(l.state.mode(), Mode::Fault(_)) {
            break;
        }
        let d = l.input(t, Event::Sample(lx));
        assert_eq!(
            d.command,
            Command::NoChange,
            "pending command is not replaced"
        );
    }
    assert_eq!(l.state.mode(), Mode::Fault(FaultReason::ActuatorNoResponse));
    let issued = l.issued();
    assert_eq!(issued.len(), 2, "{issued:?}");
    assert_eq!(issued[0].0, 0);
    assert_eq!(
        issued[1].0, 200,
        "FAULT and OFF at 200 ms after the first command"
    );
    assert!(matches!(issued[1].1, Command::Off { .. }));
    assert_eq!(l.state.confirmed(), None);
    assert_ne!(l.state.pending().map(|p| p.id), Some(first_id));
}

/// LGT-004.1, LGT-004.3: inputs stop, INPUT_TIMEOUT at 500 ms switches off;
/// a later sample does not switch the light on again.
#[test]
fn lgt_004_3_no_relighting_after_input_timeout() {
    let mut l = Loop::new();
    l.input(0, Event::ReqManual(60));
    l.input(10, Event::AckOk(1));
    l.advance_to(499, 11);
    assert_eq!(l.state.mode(), Mode::Manual(common::b(60)));
    l.advance_to(500, 500);
    let (t, event, d) = l.log.last().copied().expect("timeout decided");
    assert_eq!((t, event), (500, Event::InputTimeout));
    assert_eq!(d.kind, DecisionKind::SafeSide);
    assert_eq!(d.command, common::off(2));
    l.input(520, Event::AckOk(2));
    let d = l.input(600, Event::Sample(800));
    assert_eq!(d.command, Command::NoChange);
    assert_eq!(l.state.mode(), Mode::Off);
}

/// LGT-003.4: in FAULT, after the OFF command fails, an INPUT_TIMEOUT issues
/// nothing; only REQ_OFF tries again.
#[test]
fn lgt_003_4_fault_off_failure_then_input_timeout_issues_nothing() {
    let mut l = Loop::new();
    l.input(0, Event::ReqManual(40));
    l.input(50, Event::AckFail(1)); // FAULT, OFF id 2
    l.input(60, Event::AckFail(2)); // FAULT_OFF_FAILED, nothing issued
    l.advance_to(600, 61); // input deadline from t=0 expires at 500
    let timeouts: Vec<_> = l
        .log
        .iter()
        .filter(|(_, e, _)| *e == Event::InputTimeout)
        .collect();
    assert_eq!(timeouts.len(), 1);
    assert_eq!(timeouts[0].2.command, Command::NoChange);
    let d = l.input(700, Event::ReqOff);
    assert_eq!(d.command, common::off(3));
}
