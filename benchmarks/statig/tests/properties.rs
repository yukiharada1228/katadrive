//! Property tests with proptest (lighting.md §8: LGT-002.4, LGT-003.2,
//! LGT-003.4, LGT-004.4, LGT-005.1, LGT-005.2, LGT-005.6).
//!
//! Random input sequences (values mixed from in-range, boundary and arbitrary
//! `u32`) are fed to the controller and every step is checked. On failure
//! proptest prints the minimal case and stores its seed in
//! `tests/properties.proptest-regressions`, which is replayed on the next run.

mod common;

use lighting_statig::{
    Brightness, Command, Controller, DecisionKind, Input, Lux, Mode, Snapshot, auto_brightness,
};
use proptest::prelude::*;

fn value() -> impl Strategy<Value = u32> {
    prop_oneof![
        0u32..=10,
        prop::sample::select(vec![
            16, 17, 99, 100, 101, 255, 256, 999, 1000, 65535, 65536, 100_000, 100_001
        ]),
        0u32..=1100,
        any::<u32>(),
    ]
}

fn input() -> impl Strategy<Value = Input> {
    prop_oneof![
        Just(Input::ReqOff),
        value().prop_map(|brightness| Input::ReqManual { brightness }),
        Just(Input::ReqAuto),
        value().prop_map(|lux| Input::Sample { lux }),
        Just(Input::InputTimeout),
        // Command ids near the ones actually issued, so that acks often match.
        prop_oneof![1u32..=4, value()].prop_map(|command_id| Input::AckOk { command_id }),
        prop_oneof![1u32..=4, value()].prop_map(|command_id| Input::AckFail { command_id }),
        prop_oneof![1u32..=4, value()].prop_map(|command_id| Input::AckTimeout { command_id }),
        Just(Input::Reset),
    ]
}

fn matches_pending(s: &Snapshot, input: Input) -> bool {
    let (Input::AckOk { command_id }
    | Input::AckFail { command_id }
    | Input::AckTimeout { command_id }) = input
    else {
        return false;
    };
    s.pending
        .is_some_and(|p| u32::from(p.id.get()) == command_id)
}

proptest! {
    /// Checks the per-step invariants along a random input sequence.
    #[test]
    fn invariants_hold_for_every_step(inputs in prop::collection::vec(input(), 0..60)) {
        let mut c = Controller::new();
        for input in inputs {
            let before = c.snapshot();
            let d = c.handle(input);
            let after = c.snapshot();

            // LGT-004.4: ERROR, REJECTED and IGNORED change nothing.
            if matches!(d.kind(), DecisionKind::Error | DecisionKind::Rejected | DecisionKind::Ignored) {
                prop_assert_eq!(d.command, Command::NoChange);
                prop_assert_eq!(after, before);
            }
            // LGT-005.2: no new command while one is pending (only a matching
            // response resolves it, after which CMD may issue); ids are never 0.
            if before.pending.is_some() && !matches_pending(&before, input) {
                prop_assert_eq!(d.command, Command::NoChange);
            }
            match d.command {
                Command::NoChange => prop_assert_eq!(after.next_command_id, before.next_command_id),
                Command::Set { id, brightness } => {
                    prop_assert_eq!(id, before.next_command_id);
                    prop_assert!((1..=100).contains(&brightness.get()));
                    prop_assert_eq!(after.pending.map(|p| (p.id, p.brightness)), Some((id, brightness)));
                }
                Command::Off { id } => {
                    prop_assert_eq!(id, before.next_command_id);
                    prop_assert_eq!(after.pending.map(|p| (p.id, p.brightness)), Some((id, Brightness::OFF)));
                }
            }
            // LGT-005.1: the confirmed output changes only on a matching response.
            if after.confirmed_output != before.confirmed_output {
                prop_assert!(matches_pending(&before, input), "{:?}", input);
            }
            // LGT-005.6: a response for the pending command is never ignored.
            if matches_pending(&before, input) {
                prop_assert_ne!(d.kind(), DecisionKind::Ignored);
            }
            // LGT-003.2: FAULT is left only by RESET with the recovery condition.
            if matches!(before.mode, Mode::Fault(_)) && !matches!(after.mode, Mode::Fault(_)) {
                prop_assert_eq!(input, Input::Reset);
                prop_assert_eq!(before.pending, None);
                prop_assert_eq!(before.confirmed_output, Some(Brightness::OFF));
                prop_assert_eq!(after.mode, Mode::Off);
            }
            // LGT-003.4: in FAULT only REQ_OFF issues a command.
            if matches!(before.mode, Mode::Fault(_)) && d.command != Command::NoChange {
                prop_assert_eq!(input, Input::ReqOff);
            }
            // LGT-002.4: the AUTO brightness stays within 20..=80.
            if let Mode::Auto(a) = after.mode {
                prop_assert!((20..=80).contains(&a.get()));
            }
        }
    }

    /// Same start, same inputs, same decisions and state (deterministic).
    #[test]
    fn decisions_are_deterministic(inputs in prop::collection::vec(input(), 0..40)) {
        let (a, da) = common::run(&Snapshot::INITIAL, &inputs);
        let (b, db) = common::run(&Snapshot::INITIAL, &inputs);
        prop_assert_eq!(da, db);
        prop_assert_eq!(a.snapshot(), b.snapshot());
    }

    /// LGT-002.4: every lux in 0..=100000 gives an automatic brightness 20..=80,
    /// non-decreasing in the illuminance.
    #[test]
    fn auto_brightness_is_within_20_80(l in 0u32..=100_000) {
        let v = auto_brightness(Some(Lux::try_from(l).unwrap())).get();
        prop_assert!((20..=80).contains(&v));
        if l > 0 {
            let prev = auto_brightness(Some(Lux::try_from(l - 1).unwrap())).get();
            prop_assert!(prev <= v);
        }
    }
}
