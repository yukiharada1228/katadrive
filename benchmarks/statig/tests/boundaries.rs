//! Boundary value tests (lighting.md §5.2, §8; LGT-002.1 to LGT-002.4,
//! LGT-005.2, LGT-005.5).

mod common;

use common::{assert_unchanged, b, id, set, state, step};
use lighting_statig::{
    Brightness, Command, CommandId, DecisionKind, Input, Lux, Mode, Reason, Snapshot,
    auto_brightness,
};

#[test]
fn lgt_002_1_brightness_0_100_accepted_101_and_above_error() {
    for v in [0, 1, 99, 100] {
        let (d, after) = step(&Snapshot::INITIAL, Input::ReqManual { brightness: v });
        assert_eq!(d.kind(), DecisionKind::Accepted, "{v}");
        assert_eq!(after.mode, Mode::Manual(b(v)));
    }
    for v in [101, 255, 256, 357, u32::MAX] {
        assert_unchanged(
            &Snapshot::INITIAL,
            Input::ReqManual { brightness: v },
            DecisionKind::Error,
            Reason::InvalidBrightness,
        );
    }
    // Every value an octet can carry across a language boundary (0..=255).
    for v in 0..=255 {
        let (d, _) = step(&Snapshot::INITIAL, Input::ReqManual { brightness: v });
        let ok = v <= 100;
        assert_eq!(d.kind() == DecisionKind::Accepted, ok, "{v}");
    }
}

#[test]
fn lgt_002_2_no_rounding_or_saturation() {
    assert_eq!(Brightness::try_from(101).ok(), None);
    assert_eq!(
        Brightness::try_from(256).ok(),
        None,
        "256 must not wrap to 0"
    );
    assert_eq!(Brightness::try_from(100).map(Brightness::get), Ok(100));
    // REQ_MANUAL 0 is a valid manual brightness and issues OFF, not SET 0.
    let s = Snapshot {
        confirmed_output: Some(b(10)),
        ..Snapshot::INITIAL
    };
    let (d, after) = step(&s, Input::ReqManual { brightness: 0 });
    assert_eq!(d.command, common::off(1));
    assert_eq!(after.mode, Mode::Manual(b(0)));
}

#[test]
fn lgt_002_3_lux_0_100000_accepted_100001_error() {
    for v in [0, 100_000] {
        let (d, after) = step(&Snapshot::INITIAL, Input::Sample { lux: v });
        assert_eq!(
            (d.kind(), d.command),
            (DecisionKind::Accepted, Command::NoChange)
        );
        assert_eq!(after.last_lux.map(Lux::get), Some(v));
    }
    for v in [100_001, u32::MAX] {
        for mode in [Mode::Off, Mode::Manual(b(1)), Mode::Auto(b(20))] {
            assert_unchanged(
                &state(mode),
                Input::Sample { lux: v },
                DecisionKind::Error,
                Reason::InvalidSample,
            );
        }
    }
}

#[test]
fn lgt_002_4_auto_brightness_conversion_boundaries() {
    for (l, expected) in [
        (0, 20),
        (16, 20),
        (17, 21),
        (999, 79),
        (1000, 80),
        (100_000, 80),
    ] {
        assert_eq!(
            u32::from(auto_brightness(Some(Lux::try_from(l).unwrap())).get()),
            expected,
            "lux {l}"
        );
        // Through the state machine: AUTO + SAMPLE issues SET with the value.
        let (d, after) = step(&state(Mode::Auto(b(50))), Input::Sample { lux: l });
        assert_eq!(after.mode, Mode::Auto(b(expected)));
        assert_eq!(d.command, set(1, expected));
    }
    assert_eq!(
        auto_brightness(None).get(),
        20,
        "no sample yet counts as 0 lx"
    );
}

#[test]
fn lgt_005_2_command_id_wraps_from_65535_to_1() {
    assert_eq!(CommandId::try_from(65535).unwrap().next(), CommandId::FIRST);
    let s = Snapshot {
        next_command_id: id(65535),
        ..Snapshot::INITIAL
    };
    let (d, after) = step(&s, Input::ReqManual { brightness: 5 });
    assert_eq!(d.command, set(65535, 5));
    assert_eq!(after.next_command_id, id(1), "0 is never used");
}

#[test]
fn lgt_005_5_command_id_boundaries_0_1_65535_65536() {
    assert!(CommandId::try_from(0).is_err());
    assert_eq!(CommandId::try_from(1).map(CommandId::get), Ok(1));
    assert_eq!(CommandId::try_from(65535).map(CommandId::get), Ok(65535));
    assert!(
        CommandId::try_from(65536).is_err(),
        "no truncation modulo 65536"
    );
    for (cid, pend) in [(1, 1), (65535, 65535)] {
        let s = Snapshot {
            mode: Mode::Manual(b(9)),
            pending: common::pending(pend, 9),
            ..Snapshot::INITIAL
        };
        assert_eq!(
            step(&s, Input::AckOk { command_id: cid }).0.reason,
            Reason::AckConfirmed
        );
    }
    let s = Snapshot {
        mode: Mode::Manual(b(9)),
        pending: common::pending(1, 9),
        ..Snapshot::INITIAL
    };
    // 65537 would be 1 modulo 65536: it must be an ERROR, not a match.
    assert_unchanged(
        &s,
        Input::AckOk { command_id: 65537 },
        DecisionKind::Error,
        Reason::InvalidCommandId,
    );
}
