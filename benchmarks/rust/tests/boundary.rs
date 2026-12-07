//! Boundary value tests (lighting.md §5.2, §8).
//!
//! Test layer: boundary. Each test names the requirement ID it checks.

mod common;

use baseline_b::{
    Brightness, Command, CommandId, DecisionKind, Event, Lux, Mode, OutOfRange, Reason, State,
    decide,
};
use common::{b, id, lux, set, st};

/// LGT-002.1, LGT-002.2: 0 and 100 are accepted; 101, 255, 256 and
/// `u32::MAX` are ERROR without any rounding or saturation.
#[test]
fn lgt_002_1_brightness_boundaries() {
    let s = State::initial();
    for ok in [0, 1, 99, 100] {
        let d = decide(&s, Event::ReqManual(ok));
        assert_eq!(d.kind, DecisionKind::Accepted, "{ok}");
        assert_eq!(d.next.mode(), Mode::Manual(b(ok)), "{ok}");
    }
    for bad in [101, 255, 256, 65_535, 65_536, u32::MAX] {
        let d = decide(&s, Event::ReqManual(bad));
        assert_eq!(d.kind, DecisionKind::Error, "{bad}");
        assert_eq!(d.reason, Reason::InvalidBrightness, "{bad}");
        assert_eq!(d.command, Command::NoChange, "{bad}");
        assert_eq!(d.next, s, "{bad}: state unchanged");
        assert_eq!(Brightness::try_from(bad), Err(OutOfRange), "{bad}");
    }
}

/// LGT-002.1 (input space of a one-octet boundary): all of 0..=255.
#[test]
fn lgt_002_1_brightness_all_octet_values() {
    for raw in 0..=255_u32 {
        let d = decide(&State::initial(), Event::ReqManual(raw));
        let expected = if raw <= 100 {
            DecisionKind::Accepted
        } else {
            DecisionKind::Error
        };
        assert_eq!(d.kind, expected, "{raw}");
    }
}

/// LGT-002.3: 0 and 100000 lx are accepted, 100001 is ERROR.
#[test]
fn lgt_002_3_lux_boundaries() {
    let s = State::initial();
    for ok in [0, 100_000] {
        let d = decide(&s, Event::Sample(ok));
        assert_eq!(d.kind, DecisionKind::Accepted, "{ok}");
        assert_eq!(d.next.last_lux(), Some(lux(ok)), "{ok}");
    }
    for bad in [100_001, u32::MAX] {
        let d = decide(&s, Event::Sample(bad));
        assert_eq!(
            (d.kind, d.reason),
            (DecisionKind::Error, Reason::InvalidSample)
        );
        assert_eq!(d.next, s);
        assert_eq!(Lux::try_from(bad), Err(OutOfRange));
    }
}

/// LGT-002.4: conversion boundaries of §5.2 (0, 16, 17, 999, 1000, 100000)
/// and "no sample yet" counts as 0 lx.
#[test]
fn lgt_002_4_auto_conversion_boundaries() {
    for (lx, expected) in [
        (0, 20),
        (16, 20),
        (17, 21),
        (999, 79),
        (1000, 80),
        (100_000, 80),
    ] {
        assert_eq!(
            Brightness::auto_from(Some(lux(lx))).percent(),
            expected,
            "{lx} lx"
        );
        // Through the decision function as well: AUTO then SAMPLE.
        let in_auto = st(Mode::Auto(b(50)), Some(50), None, None, 1);
        let d = decide(&in_auto, Event::Sample(lx));
        assert_eq!(d.next.mode(), Mode::Auto(b(expected.into())), "{lx} lx");
    }
    assert_eq!(Brightness::auto_from(None).percent(), 20);
    let d = decide(&State::initial(), Event::ReqAuto);
    assert_eq!(d.next.mode(), Mode::Auto(b(20)));
}

/// LGT-005.5: command IDs 0 and 65536 are ERROR, 1 and 65535 are valid.
#[test]
fn lgt_005_5_command_id_boundaries() {
    assert_eq!(CommandId::try_from(0), Err(OutOfRange));
    assert_eq!(CommandId::try_from(1).map(CommandId::get), Ok(1));
    assert_eq!(CommandId::try_from(65_535).map(CommandId::get), Ok(65_535));
    assert_eq!(CommandId::try_from(65_536), Err(OutOfRange));
    // 65537 must not be read as 1 (no truncation modulo 65536).
    assert_eq!(CommandId::try_from(65_537), Err(OutOfRange));

    let pending_1 = st(Mode::Manual(b(10)), None, common::pend(1, 10), None, 2);
    let pending_max = st(Mode::Manual(b(10)), None, common::pend(65_535, 10), None, 1);
    for ev in [Event::AckOk, Event::AckFail, Event::AckTimeout] {
        for bad in [0, 65_536, 65_537, u32::MAX] {
            let d = decide(&pending_1, ev(bad));
            assert_eq!(
                (d.kind, d.reason),
                (DecisionKind::Error, Reason::InvalidCommandId),
                "{bad}"
            );
            assert_eq!(d.next, pending_1);
        }
        assert_ne!(decide(&pending_1, ev(1)).kind, DecisionKind::Error);
        assert_ne!(decide(&pending_max, ev(65_535)).kind, DecisionKind::Error);
    }
}

/// LGT-005.2: the command ID after 65535 is 1, never 0.
#[test]
fn lgt_005_2_command_id_wraps() {
    let s = st(Mode::Off, Some(0), None, None, 65_535);
    let d1 = decide(&s, Event::ReqManual(10));
    assert_eq!(d1.command, set(65_535, 10));
    assert_eq!(d1.next.next_id(), id(1));
    let d2 = decide(&d1.next, Event::AckOk(65_535));
    let d3 = decide(&d2.next, Event::ReqManual(20));
    assert_eq!(d3.command, set(1, 20));
    assert_eq!(d3.next.next_id(), id(2));
}

/// LGT-003.2: the recovery condition needs both "no pending command" and
/// "confirmed output 0".
#[test]
fn lgt_003_2_recovery_condition_boundaries() {
    use common::{FAILED, pend};
    let cases = [
        (st(FAILED, Some(0), None, None, 3), DecisionKind::Accepted),
        (st(FAILED, Some(1), None, None, 3), DecisionKind::Rejected),
        (st(FAILED, None, None, None, 3), DecisionKind::Rejected),
        (
            st(FAILED, Some(0), pend(2, 0), None, 3),
            DecisionKind::Rejected,
        ),
    ];
    for (s, expected) in cases {
        assert_eq!(decide(&s, Event::Reset).kind, expected, "{s:?}");
    }
}
