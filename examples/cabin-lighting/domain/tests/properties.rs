//! Property tests of `decide` with proptest (Issue E08-02).
//!
//! States are generated as the result of an arbitrary event sequence from
//! the initial state, so every generated state is reachable through
//! `decide` (there is no public constructor from parts, ADR-0008 S-8).
//! Each property names the requirement it checks. Failing cases are shrunk
//! and printed; they are not persisted to files (`failure_persistence:
//! None`), so record a failing input in the test or the PR.

use kd_lighting_domain::{
    AutoBrightness, Command, Decision, DecisionKind, LightingEvent, LightingState, Lux, Reason,
    RejectedReason, RequestedMode, SafeSideReason, decide, decision::AcceptedReason,
};
use proptest::prelude::*;

/// Command IDs biased to the first few IDs (so acknowledgements often match
/// the pending command), the wrap point and the invalid values.
fn command_id() -> impl Strategy<Value = u32> {
    prop_oneof![
        6 => 1..=8_u32,
        1 => Just(0_u32),
        1 => Just(65_535_u32),
        1 => Just(65_536_u32),
        1 => any::<u32>(),
    ]
}

/// Raw values around the valid range `0..=limit`.
fn raw(limit: u32) -> impl Strategy<Value = u32> {
    prop_oneof![
        4 => 0..=limit,
        1 => Just(0_u32),
        1 => Just(limit),
        1 => Just(limit + 1),
        1 => any::<u32>(),
    ]
}

fn event() -> impl Strategy<Value = LightingEvent> {
    prop_oneof![
        Just(LightingEvent::ReqOff),
        raw(100).prop_map(|brightness| LightingEvent::ReqManual { brightness }),
        Just(LightingEvent::ReqAuto),
        raw(100_000).prop_map(|lux| LightingEvent::Sample { lux }),
        Just(LightingEvent::InputTimeout),
        command_id().prop_map(|command_id| LightingEvent::AckOk { command_id }),
        command_id().prop_map(|command_id| LightingEvent::AckFail { command_id }),
        command_id().prop_map(|command_id| LightingEvent::AckTimeout { command_id }),
        Just(LightingEvent::Reset),
    ]
}

fn run(events: &[LightingEvent]) -> LightingState {
    let mut s = LightingState::initial();
    for &e in events {
        s = decide(&s, e).next_state(&s);
    }
    s
}

/// A reachable state: the result of up to 40 events from the initial state.
fn state() -> impl Strategy<Value = LightingState> {
    prop::collection::vec(event(), 0..40).prop_map(|v| run(&v))
}

/// A reachable state in FAULT: an arbitrary prefix, then a failed command
/// (entering FAULT if not already there), then an arbitrary suffix. States
/// that left FAULT in the suffix are filtered out by the property.
fn fault_state() -> impl Strategy<Value = LightingState> {
    (
        prop::collection::vec(event(), 0..30),
        prop::collection::vec(event(), 0..10),
    )
        .prop_map(|(prefix, suffix)| {
            let mut s = run(&prefix);
            if !is_fault(s.mode()) {
                if s.pending().is_none() {
                    let brightness = if s.confirmed_output().map(|b| b.percent()) == Some(50) {
                        60
                    } else {
                        50
                    };
                    s = decide(&s, LightingEvent::ReqManual { brightness }).next_state(&s);
                }
                let id = u32::from(s.pending().expect("a command is pending").id().get());
                s = decide(&s, LightingEvent::AckFail { command_id: id }).next_state(&s);
                assert!(is_fault(s.mode()));
            }
            for &e in &suffix {
                s = decide(&s, e).next_state(&s);
            }
            s
        })
}

const fn is_fault(m: RequestedMode) -> bool {
    match m {
        RequestedMode::Fault(_) => true,
        RequestedMode::Off | RequestedMode::Manual(_) | RequestedMode::Auto(_) => false,
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2048,
        failure_persistence: None,
        ..ProptestConfig::default()
    })]

    /// CORE-04: the same input gives the same decision. Two calls on the same
    /// state value, and a call on an independent copy, agree; the input state
    /// is not changed by the call.
    #[test]
    fn core_04_same_input_same_decision(s in state(), e in event()) {
        let copy = s;
        let first = decide(&s, e);
        let second = decide(&s, e);
        let third = decide(&copy, e);
        prop_assert_eq!(first, second);
        prop_assert_eq!(first, third);
        prop_assert_eq!(s, copy, "the argument state is unchanged");
    }

    /// CORE-04: replaying the same event sequence twice from the initial
    /// state gives the same decisions at every step.
    #[test]
    fn core_04_same_sequence_same_decisions(events in prop::collection::vec(event(), 0..60)) {
        let mut a = LightingState::initial();
        let mut b = LightingState::initial();
        for &e in &events {
            let da = decide(&a, e);
            let db = decide(&b, e);
            prop_assert_eq!(da, db);
            a = da.next_state(&a);
            b = db.next_state(&b);
        }
        prop_assert_eq!(a, b);
    }

    /// LGT-004.4, lighting.md §5.5: REJECTED, IGNORED and ERROR keep the
    /// state and issue no command; ERROR exactly when a value is out of range.
    #[test]
    fn lgt_004_4_error_rejected_ignored_change_nothing(s in state(), e in event()) {
        let d = decide(&s, e);
        let out_of_range = match e {
            LightingEvent::ReqManual { brightness } => brightness > 100,
            LightingEvent::Sample { lux } => lux > 100_000,
            LightingEvent::AckOk { command_id }
            | LightingEvent::AckFail { command_id }
            | LightingEvent::AckTimeout { command_id } => command_id == 0 || command_id > 65_535,
            LightingEvent::ReqOff
            | LightingEvent::ReqAuto
            | LightingEvent::InputTimeout
            | LightingEvent::Reset => false,
        };
        prop_assert_eq!(d.kind() == DecisionKind::Error, out_of_range);
        prop_assert_eq!(d.reason().kind(), d.kind());
        match d.kind() {
            DecisionKind::Rejected | DecisionKind::Ignored | DecisionKind::Error => {
                prop_assert_eq!(d.next_state(&s), s);
                prop_assert_eq!(d.command(), Command::NoChange);
            }
            DecisionKind::Accepted | DecisionKind::SafeSide => {}
        }
    }

    /// LGT-005.2, RT-01: while a command is pending no new command is issued;
    /// at most one command per call; an issued command becomes the pending
    /// command with the old next ID, and the next ID advances (65535 -> 1).
    #[test]
    fn lgt_005_2_no_command_while_pending(s in state(), e in event()) {
        let d = decide(&s, e);
        let next = d.next_state(&s);
        match d.command() {
            Command::NoChange => {}
            Command::Set { id, .. } | Command::Off { id } => {
                prop_assert!(s.pending().is_none()
                    || matches!(e, LightingEvent::AckOk { .. } | LightingEvent::AckFail { .. } | LightingEvent::AckTimeout { .. }),
                    "a command is issued while pending only after the pending one is resolved");
                prop_assert_eq!(id, s.next_command_id());
                prop_assert_eq!(next.pending().map(|p| p.id()), Some(id));
                prop_assert_eq!(next.next_command_id(), id.next());
            }
        }
        if let Some(p) = s.pending() {
            let resolved_by_event = match e {
                LightingEvent::AckOk { command_id }
                | LightingEvent::AckFail { command_id }
                | LightingEvent::AckTimeout { command_id } => command_id == u32::from(p.id().get()),
                LightingEvent::ReqOff
                | LightingEvent::ReqManual { .. }
                | LightingEvent::ReqAuto
                | LightingEvent::Sample { .. }
                | LightingEvent::InputTimeout
                | LightingEvent::Reset => false,
            };
            if !resolved_by_event {
                prop_assert_eq!(d.command(), Command::NoChange);
                prop_assert_eq!(next.pending(), Some(p), "the pending command is not replaced");
            }
        }
    }

    /// LGT-005.6, LGT-005.3: an acknowledgement or deadline that matches the
    /// pending command is never IGNORED and resolves it; one that does not
    /// match (with a valid ID) is IGNORED.
    #[test]
    fn lgt_005_6_matching_ack_is_never_ignored(s in state(), kind in 0..3_u8, other in 1..=65_535_u32) {
        let make = |command_id| match kind {
            0 => LightingEvent::AckOk { command_id },
            1 => LightingEvent::AckFail { command_id },
            _ => LightingEvent::AckTimeout { command_id },
        };
        match s.pending() {
            Some(p) => {
                let id = u32::from(p.id().get());
                let d = decide(&s, make(id));
                prop_assert!(d.kind() == DecisionKind::Accepted || d.kind() == DecisionKind::SafeSide);
                prop_assert_ne!(d.next_state(&s).pending(), Some(p));
                if other != id {
                    prop_assert_eq!(decide(&s, make(other)).kind(), DecisionKind::Ignored);
                }
            }
            None => prop_assert_eq!(decide(&s, make(other)).kind(), DecisionKind::Ignored),
        }
    }

    /// LGT-005.1, LGT-005.4: the confirmed output changes only on a matching
    /// acknowledgement: to the pending target on success, to unknown on
    /// failure or deadline.
    #[test]
    fn lgt_005_1_confirmed_output_changes_only_on_matching_ack(s in state(), e in event()) {
        let d = decide(&s, e);
        let next = d.next_state(&s);
        if next.confirmed_output() != s.confirmed_output() {
            let p = s.pending().expect("a pending command was resolved");
            match e {
                LightingEvent::AckOk { command_id } => {
                    prop_assert_eq!(command_id, u32::from(p.id().get()));
                    prop_assert_eq!(next.confirmed_output(), Some(p.brightness()));
                }
                LightingEvent::AckFail { command_id } | LightingEvent::AckTimeout { command_id } => {
                    prop_assert_eq!(command_id, u32::from(p.id().get()));
                    prop_assert_eq!(next.confirmed_output(), None);
                }
                LightingEvent::ReqOff
                | LightingEvent::ReqManual { .. }
                | LightingEvent::ReqAuto
                | LightingEvent::Sample { .. }
                | LightingEvent::InputTimeout
                | LightingEvent::Reset => prop_assert!(false, "confirmed output changed by {:?}", e),
            }
        }
    }

    /// LGT-003.1, LGT-003.2, LGT-003.4: in FAULT only REQ_OFF issues a
    /// command, lighting requests are rejected, and FAULT is left only by an
    /// accepted RESET with no pending command and off confirmed.
    #[test]
    fn lgt_003_fault_rules(s in fault_state(), e in event()) {
        prop_assume!(is_fault(s.mode()));
        let d = decide(&s, e);
        let next = d.next_state(&s);
        if d.command() != Command::NoChange {
            prop_assert_eq!(e, LightingEvent::ReqOff);
        }
        match e {
            LightingEvent::ReqManual { brightness } if brightness <= 100 => {
                prop_assert_eq!(d, Decision::Rejected(RejectedReason::FaultActive));
            }
            LightingEvent::ReqAuto => {
                prop_assert_eq!(d, Decision::Rejected(RejectedReason::FaultActive));
            }
            LightingEvent::ReqOff
            | LightingEvent::ReqManual { .. }
            | LightingEvent::Sample { .. }
            | LightingEvent::InputTimeout
            | LightingEvent::AckOk { .. }
            | LightingEvent::AckFail { .. }
            | LightingEvent::AckTimeout { .. }
            | LightingEvent::Reset => {}
        }
        if !is_fault(next.mode()) {
            prop_assert_eq!(e, LightingEvent::Reset);
            prop_assert_eq!(d.reason(), Reason::Accepted(AcceptedReason::ResetAccepted));
            prop_assert_eq!(next.mode(), RequestedMode::Off);
            prop_assert!(s.pending().is_none());
            prop_assert_eq!(s.confirmed_output().map(|b| b.percent()), Some(0));
        }
    }

    /// LGT-003.3: FAULT is entered only from a matching failure or deadline,
    /// together with an OFF command.
    #[test]
    fn lgt_003_3_fault_entry(s in state(), e in event()) {
        prop_assume!(!is_fault(s.mode()));
        let d = decide(&s, e);
        if is_fault(d.next_state(&s).mode()) {
            prop_assert!(matches!(
                d.reason(),
                Reason::SafeSide(SafeSideReason::ActuatorFailed | SafeSideReason::ActuatorNoResponse)
            ));
            let is_off = matches!(d.command(), Command::Off { .. });
            prop_assert!(is_off, "OFF issued on FAULT entry");
        }
    }

    /// LGT-004.1, LGT-004.3: INPUT_TIMEOUT is SAFE_SIDE in every state,
    /// targets off, forgets the ambient light, and never switches on.
    #[test]
    fn lgt_004_1_input_timeout_targets_off(s in state()) {
        let d = decide(&s, LightingEvent::InputTimeout);
        let next = d.next_state(&s);
        prop_assert_eq!(d.reason(), Reason::SafeSide(SafeSideReason::InputTimeoutSafeOff));
        prop_assert_eq!(next.mode().target_output().percent(), 0);
        prop_assert_eq!(next.last_lux(), None);
        let is_set = matches!(d.command(), Command::Set { .. });
        prop_assert!(!is_set, "no SET on INPUT_TIMEOUT");
        if is_fault(s.mode()) {
            prop_assert_eq!(next.mode(), s.mode());
            prop_assert_eq!(d.command(), Command::NoChange);
        } else {
            prop_assert_eq!(next.mode(), RequestedMode::Off);
        }
    }

    /// lighting.md §5.3: a SET never has brightness 0 (by type) and an OFF
    /// command is issued only for target 0.
    #[test]
    fn set_and_off_match_the_target(s in state(), e in event()) {
        let d = decide(&s, e);
        let next = d.next_state(&s);
        match d.command() {
            Command::NoChange => {}
            Command::Set { brightness, .. } => {
                prop_assert!(brightness.percent() >= 1);
                prop_assert_eq!(next.pending().map(|p| p.brightness()), Some(brightness.brightness()));
            }
            Command::Off { .. } => {
                prop_assert_eq!(next.pending().map(|p| p.brightness().percent()), Some(0));
            }
        }
    }
}

/// LGT-002.4: every illuminance 0..=100000 converts to 20..=80, the formula
/// holds exactly, and the boundary values of lighting.md §5.2.
#[test]
fn lgt_002_4_auto_brightness_all_lux() {
    for lx in 0..=100_000_u32 {
        let l = Lux::try_from(lx).expect("valid lux");
        let a = AutoBrightness::from_lux(Some(l)).percent();
        let expected = 20 + (60 * lx.min(1000)) / 1000;
        assert_eq!(u32::from(a), expected, "lux {lx}");
        assert!((20..=80).contains(&a));
    }
    let at = |lx: u32| AutoBrightness::from_lux(Some(Lux::try_from(lx).expect("lux"))).percent();
    assert_eq!(
        [at(0), at(16), at(17), at(999), at(1000), at(100_000)],
        [20, 20, 21, 79, 80, 80]
    );
    assert_eq!(AutoBrightness::from_lux(None).percent(), 20);
}
