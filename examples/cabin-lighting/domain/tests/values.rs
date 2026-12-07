//! Checked values: exhaustive and boundary tests (E07-02; LGT-002, CORE-02).
//!
//! The expected results are written from lighting.md §4 and §5.2 as plain
//! range predicates, independently of the implementation.

use kd_lighting_domain::{AutoBrightness, Brightness, CommandId, Lux, OnBrightness, OutOfRange};

/// LGT-002.1, LGT-002.2: for every u8, `Brightness::try_from` succeeds
/// exactly for 0..=100 and keeps the value unchanged (no rounding or
/// saturation).
#[test]
fn lgt_002_brightness_all_u8() {
    let mut accepted = 0u32;
    for raw in 0..=u8::MAX {
        let spec_ok = raw <= 100;
        match Brightness::try_from(raw) {
            Ok(b) => {
                assert!(spec_ok, "{raw} was accepted");
                assert_eq!(b.percent(), raw);
                assert_eq!(u8::from(b), raw);
                assert_eq!(b.is_off(), raw == 0);
                accepted += 1;
            }
            Err(e) => {
                assert!(!spec_ok, "{raw} was rejected");
                assert_eq!(e, OutOfRange);
            }
        }
    }
    assert_eq!(accepted, 101);
}

/// LGT-002.2: the u32 constructor agrees with the u8 one below 256 and
/// rejects every larger value instead of truncating it modulo 256.
#[test]
fn lgt_002_brightness_u32_boundaries() {
    for raw in 0..=u8::MAX {
        assert_eq!(
            Brightness::try_from(u32::from(raw)),
            Brightness::try_from(raw)
        );
    }
    for raw in [256, 257, 356, 65_535, 65_536, u32::MAX] {
        assert_eq!(Brightness::try_from(raw), Err(OutOfRange), "{raw}");
    }
    assert_eq!(
        Brightness::try_from(100u32).map(Brightness::percent),
        Ok(100)
    );
}

/// lighting.md §4: the AUTO parameter is 20..=80, for every u8.
#[test]
fn lgt_001_auto_brightness_all_u8() {
    for raw in 0..=u8::MAX {
        let spec_ok = (20..=80).contains(&raw);
        let got = AutoBrightness::try_from(raw);
        assert_eq!(got.is_ok(), spec_ok, "{raw}");
        if let Ok(a) = got {
            assert_eq!(a.percent(), raw);
            assert_eq!(Brightness::from(a).percent(), raw);
        }
        if let Ok(b) = Brightness::try_from(raw) {
            assert_eq!(AutoBrightness::try_from(b), got);
        }
    }
}

/// lighting.md §5.3 (ADR-0008 D-6): the brightness of a SET is 1..=100, for
/// every u8.
#[test]
fn set_brightness_all_u8() {
    for raw in 0..=u8::MAX {
        let spec_ok = (1..=100).contains(&raw);
        let got = OnBrightness::try_from(raw);
        assert_eq!(got.is_ok(), spec_ok, "{raw}");
        if let Ok(o) = got {
            assert_eq!(o.percent(), raw);
            assert_eq!(Brightness::from(o).percent(), raw);
        }
        if let Ok(b) = Brightness::try_from(raw) {
            assert_eq!(OnBrightness::try_from(b), got);
        }
    }
}

/// LGT-002.3: illuminance 0..=100000.
#[test]
fn lgt_002_lux_boundaries() {
    for raw in [0, 1, 1_000, 99_999, 100_000] {
        assert_eq!(Lux::try_from(raw).map(Lux::get), Ok(raw), "{raw}");
    }
    for raw in [100_001, 100_002, 1_000_000, u32::MAX] {
        assert_eq!(Lux::try_from(raw), Err(OutOfRange), "{raw}");
    }
}

/// LGT-005.2, LGT-005.5: command ID 1..=65535; 0 and 65536 and above are
/// rejected (no truncation modulo 65536).
#[test]
fn lgt_005_command_id_boundaries() {
    assert_eq!(CommandId::try_from(0u16), Err(OutOfRange));
    for raw in 1..=u16::MAX {
        assert_eq!(CommandId::try_from(raw).map(CommandId::get), Ok(raw));
    }
    for raw in [0u32, 65_536, 65_537, 131_072, u32::MAX] {
        assert_eq!(CommandId::try_from(raw), Err(OutOfRange), "{raw}");
    }
    assert_eq!(CommandId::try_from(1u32), Ok(CommandId::FIRST));
    assert_eq!(CommandId::try_from(65_535u32), Ok(CommandId::LAST));
}

/// LGT-005.2: the ID after 65535 is 1, never 0.
#[test]
fn lgt_005_command_id_wraps_to_one() {
    assert_eq!(CommandId::LAST.next(), CommandId::FIRST);
    assert_eq!(CommandId::FIRST.next().get(), 2);
    assert_eq!(
        CommandId::try_from(65_534u16).map(CommandId::next),
        Ok(CommandId::LAST)
    );
}
