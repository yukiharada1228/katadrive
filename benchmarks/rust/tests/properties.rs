//! Property tests with proptest (lighting.md §8 "プロパティテスト").
//!
//! Test layer: property. Each property names the requirement IDs it checks.
//! A failing case is shrunk and its seed is saved by proptest under
//! `proptest-regressions/` so that it is replayed on the next run.

mod common;

use baseline_b::{
    Brightness, Command, CommandId, DecisionKind, Event, FaultReason, Lux, Mode, Pending, State,
    decide,
};
use proptest::prelude::*;

/// Command IDs biased to a few small values and the wrap point, so that
/// acknowledgements often match the pending command.
fn command_id() -> impl Strategy<Value = u32> {
    prop_oneof![1..=6_u32, Just(65_535_u32), 1..=65_535_u32]
}

/// Raw integers for event values: the interesting boundaries and anything.
fn raw(limit: u32) -> impl Strategy<Value = u32> {
    prop_oneof![
        0..=limit,
        Just(limit),
        Just(limit + 1),
        Just(65_535_u32),
        Just(65_536_u32),
        any::<u32>(),
    ]
}

fn event() -> impl Strategy<Value = Event> {
    prop_oneof![
        Just(Event::ReqOff),
        raw(100).prop_map(Event::ReqManual),
        Just(Event::ReqAuto),
        raw(100_000).prop_map(Event::Sample),
        Just(Event::InputTimeout),
        prop_oneof![command_id(), Just(0_u32), any::<u32>()].prop_map(Event::AckOk),
        prop_oneof![command_id(), Just(0_u32), any::<u32>()].prop_map(Event::AckFail),
        prop_oneof![command_id(), Just(0_u32), any::<u32>()].prop_map(Event::AckTimeout),
        Just(Event::Reset),
    ]
}

/// Brightness in `range`, biased to its ends (0 matters for CMD(t) rule 2
/// and the recovery condition).
fn brightness(range: std::ops::RangeInclusive<u32>) -> impl Strategy<Value = Brightness> {
    let (lo, hi) = (*range.start(), *range.end());
    prop_oneof![Just(lo), Just(hi), range].prop_map(|p| Brightness::try_from(p).expect("in range"))
}

fn mode() -> impl Strategy<Value = Mode> {
    prop_oneof![
        Just(Mode::Off),
        brightness(0..=100).prop_map(Mode::Manual),
        brightness(20..=80).prop_map(Mode::Auto),
        Just(Mode::Fault(FaultReason::ActuatorFailed)),
        Just(Mode::Fault(FaultReason::ActuatorNoResponse)),
    ]
}

/// Any state that `State::from_parts` accepts.
fn state() -> impl Strategy<Value = State> {
    (
        mode(),
        proptest::option::of(brightness(0..=100)),
        proptest::option::of((command_id(), brightness(0..=100))),
        proptest::option::of((0..=100_000_u32).prop_map(|l| Lux::try_from(l).expect("in range"))),
        command_id(),
    )
        .prop_map(|(mode, confirmed, pending, lux, next)| {
            let pending = pending.map(|(id, target)| Pending {
                id: CommandId::try_from(id).expect("in range"),
                target,
            });
            let next = CommandId::try_from(next).expect("in range");
            State::from_parts(mode, confirmed, pending, lux, next).expect("valid parts")
        })
}

fn acked_id(event: Event) -> Option<u32> {
    match event {
        Event::AckOk(n) | Event::AckFail(n) | Event::AckTimeout(n) => Some(n),
        _ => None,
    }
}

fn matches_pending(s: &State, event: Event) -> bool {
    acked_id(event)
        .zip(s.pending())
        .is_some_and(|(n, p)| n == u32::from(p.id.get()))
}

/// Invariants that every reachable state satisfies (LGT-001, LGT-002.4).
fn check_state(s: &State) -> Result<(), TestCaseError> {
    if let Mode::Auto(b) = s.mode() {
        prop_assert!((20..=80).contains(&b.percent()), "AUTO {b:?}");
    }
    Ok(())
}

/// Invariants of a single decision (LGT-002.2, LGT-004.4, LGT-005.x,
/// LGT-003.x).
fn check_decision(s: &State, event: Event) -> Result<(), TestCaseError> {
    let d = decide(s, event);
    let next = d.next;
    let in_fault = matches!(s.mode(), Mode::Fault(_));
    let matched = matches_pending(s, event);

    // Determinism.
    prop_assert_eq!(decide(s, event), d);

    // LGT-004.4, LGT-003.1, LGT-005.3: ERROR / REJECTED / IGNORED leave the
    // state alone and issue nothing.
    if matches!(
        d.kind,
        DecisionKind::Error | DecisionKind::Rejected | DecisionKind::Ignored
    ) {
        prop_assert_eq!(next, *s);
        prop_assert_eq!(d.command, Command::NoChange);
    }

    // LGT-005.2: while a command is pending, nothing new is issued unless
    // this event resolves the pending command.
    if s.pending().is_some() && !matched {
        prop_assert_eq!(d.command, Command::NoChange);
    }
    // SET is 1..=100; 0 is OFF. The new command becomes the pending one and
    // uses the previous "next ID".
    match d.command {
        Command::NoChange => {}
        Command::Set { id, brightness } => {
            prop_assert!(!brightness.is_off());
            prop_assert_eq!(id, s.next_id());
            prop_assert_eq!(
                next.pending(),
                Some(Pending {
                    id,
                    target: brightness
                })
            );
        }
        Command::Off { id } => {
            prop_assert_eq!(id, s.next_id());
            prop_assert_eq!(
                next.pending(),
                Some(Pending {
                    id,
                    target: Brightness::OFF
                })
            );
        }
    }

    // LGT-005.1, LGT-005.4: the confirmed output changes only on a matching
    // acknowledgement: success -> the pending target, failure/timeout -> unknown.
    if next.confirmed() != s.confirmed() {
        prop_assert!(matched, "confirmed output changed without a matching ack");
        match event {
            Event::AckOk(_) => {
                prop_assert_eq!(next.confirmed(), s.pending().map(|p| p.target));
            }
            _ => prop_assert_eq!(next.confirmed(), None),
        }
    }

    // LGT-005.6: a matching ack / timeout is never ignored.
    if matched {
        prop_assert_ne!(d.kind, DecisionKind::Ignored);
    }

    // LGT-003.2: FAULT is left only by RESET with the recovery condition.
    if in_fault && !matches!(next.mode(), Mode::Fault(_)) {
        prop_assert_eq!(event, Event::Reset);
        prop_assert!(s.pending().is_none() && s.confirmed() == Some(Brightness::OFF));
        prop_assert_eq!(next.mode(), Mode::Off);
    }
    // LGT-003.3: FAULT is entered only by a matching failure or timeout, and
    // OFF is issued at the same time.
    if !in_fault && matches!(next.mode(), Mode::Fault(_)) {
        prop_assert!(matched && matches!(event, Event::AckFail(_) | Event::AckTimeout(_)));
        prop_assert!(
            matches!(d.command, Command::Off { .. }),
            "OFF issued on FAULT entry"
        );
    }
    // LGT-003.4: in FAULT only REQ_OFF issues a command.
    if in_fault && d.command != Command::NoChange {
        prop_assert_eq!(event, Event::ReqOff);
    }
    // LGT-004.1: INPUT_TIMEOUT is SAFE_SIDE and targets off.
    if event == Event::InputTimeout {
        prop_assert_eq!(d.kind, DecisionKind::SafeSide);
        prop_assert_eq!(next.mode().target(), Brightness::OFF);
        prop_assert_eq!(next.last_lux(), None);
    }
    check_state(&next)
}

proptest! {
    /// LGT-002.4: for every valid illuminance, the automatic brightness is
    /// within 20..=80 and does not decrease with more light.
    #[test]
    fn lgt_002_4_auto_brightness_range_and_monotone(lx in 0..=99_999_u32) {
        let a = Brightness::auto_from(Some(Lux::try_from(lx).unwrap())).percent();
        let b = Brightness::auto_from(Some(Lux::try_from(lx + 1).unwrap())).percent();
        prop_assert!((20..=80).contains(&a));
        prop_assert!(a <= b);
    }

    /// LGT-002.1, LGT-002.2: outside FAULT a manual request is accepted iff
    /// the value is 0..=100, and then exactly that value is used.
    #[test]
    fn lgt_002_1_manual_accepted_iff_in_range(raw in any::<u32>(), s in state()) {
        prop_assume!(!matches!(s.mode(), Mode::Fault(_)));
        let d = decide(&s, Event::ReqManual(raw));
        if raw <= 100 {
            prop_assert_eq!(d.kind, DecisionKind::Accepted);
            prop_assert_eq!(d.next.mode(), Mode::Manual(Brightness::try_from(raw).unwrap()));
        } else {
            prop_assert_eq!(d.kind, DecisionKind::Error);
            prop_assert_eq!(d.next, s);
        }
    }

    /// One decision from any valid state satisfies all decision invariants.
    #[test]
    fn single_decision_invariants(s in state(), e in event()) {
        check_decision(&s, e)?;
    }

    /// LGT-001, LGT-005.2: sequences from the initial state. Acknowledgement
    /// IDs are biased to 1..=6, the first IDs issued from the initial state,
    /// so that commands are often resolved within a sequence.
    #[test]
    fn reachable_sequences_keep_invariants(events in proptest::collection::vec(event(), 0..64)) {
        let mut s = State::initial();
        for e in events {
            check_decision(&s, e)?;
            s = decide(&s, e).next;
        }
    }

    /// LGT-003.1: in FAULT, valid lighting requests are REJECTED.
    #[test]
    fn lgt_003_1_fault_rejects_lighting(s in state(), raw in 0..=100_u32) {
        prop_assume!(matches!(s.mode(), Mode::Fault(_)));
        for e in [Event::ReqManual(raw), Event::ReqAuto] {
            let d = decide(&s, e);
            prop_assert_eq!(d.kind, DecisionKind::Rejected);
            prop_assert_eq!(d.next, s);
        }
    }
}
