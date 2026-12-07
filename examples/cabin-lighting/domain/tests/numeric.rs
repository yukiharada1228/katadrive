//! Numeric operations: boundary values of every operation (E07-03; CORE-05,
//! LGT-002, LGT-005).
//!
//! One test per operation ID of `docs/domain/numeric-spec.md` (NUM-01 ..
//! NUM-07). Each test covers the lower and upper limit of the operation's
//! input and the first value outside it. The expected values are written
//! from lighting.md §5.2 independently of the implementation; the test
//! oracle of the automatic brightness uses `u64` so that it cannot overflow.

use kd_lighting_domain::{AutoBrightness, Brightness, CommandId, Lux, OutOfRange};

/// NUM-01: u32 -> Brightness. Lower limit 0, upper limit 100, then 101, the
/// u8 limit 255/256 and u32::MAX. No truncation modulo 256.
#[test]
fn num_01_brightness_from_u32_boundaries() {
    for (raw, ok) in [
        (0u32, true),
        (100, true),
        (101, false),
        (255, false),
        (256, false),
        (356, false), // 356 mod 256 = 100 would be accepted by a truncation
        (u32::MAX, false),
    ] {
        let r = Brightness::try_from(raw);
        if ok {
            assert_eq!(r.map(|b| u32::from(b.percent())), Ok(raw), "{raw}");
        } else {
            assert_eq!(r, Err(OutOfRange), "{raw}");
        }
    }
}

/// NUM-02: u32 -> CommandId. Lower limit 1 (0 rejected), upper limit 65535,
/// then 65536 and 65537 (no truncation modulo 65536) and u32::MAX.
#[test]
fn num_02_command_id_from_u32_boundaries() {
    for (raw, ok) in [
        (0u32, false),
        (1, true),
        (65_535, true),
        (65_536, false),
        (65_537, false),
        (u32::MAX, false),
    ] {
        let r = CommandId::try_from(raw);
        if ok {
            assert_eq!(r.map(|c| u32::from(c.get())), Ok(raw), "{raw}");
        } else {
            assert_eq!(r, Err(OutOfRange), "{raw}");
        }
    }
}

/// NUM-03: CommandId::next. Lower limit 1 -> 2, upper limit 65535 -> 1
/// (never 0), and 65534 -> 65535.
#[test]
fn num_03_command_id_next_boundaries() {
    let id = |n: u16| CommandId::try_from(n).expect("valid id");
    assert_eq!(id(1).next(), id(2));
    assert_eq!(id(65_534).next(), id(65_535));
    assert_eq!(id(65_535).next(), id(1));
    assert_eq!(CommandId::LAST.next(), CommandId::FIRST);
    // Every successor is non-zero and +1 except at the upper limit.
    for n in 1..=u16::MAX {
        let next = id(n).next().get();
        assert_ne!(next, 0);
        assert_eq!(
            u32::from(next),
            if n == u16::MAX { 1 } else { u32::from(n) + 1 }
        );
    }
}

fn auto(lux: u32) -> u8 {
    AutoBrightness::from_lux(Lux::try_from(lux).expect("valid lux")).percent()
}

/// Oracle of lighting.md §5.2 in u64 (cannot overflow for u32 input).
fn auto_oracle(lux: u32) -> u64 {
    20 + 60 * u64::from(lux.min(1000)) / 1000
}

/// NUM-04 .. NUM-07 (LGT-002.4): the boundary values of lighting.md §5.2
/// and the limits of each step: lux 0 (lower limit of the cap), 1000 (the
/// knee, product 60000 = the u16 bound of NUM-05), 1001 (first capped
/// value), 65535/65536 (the u32 -> u16 narrowing of NUM-04), 100000 (upper
/// limit of Lux).
#[test]
fn num_04_07_auto_brightness_boundaries() {
    for (lux, expected) in [
        (0u32, 20u8),
        (16, 20),
        (17, 21),
        (999, 79),
        (1000, 80),
        (1001, 80),
        (65_535, 80),
        (65_536, 80),
        (100_000, 80),
    ] {
        assert_eq!(auto(lux), expected, "lux {lux}");
    }
}

/// NUM-04 .. NUM-07: every valid illuminance (0..=100000) gives the value of
/// the formula, which is within 20..=80; the result never decreases as the
/// illuminance grows. This covers every input of the checked steps, so the
/// unreachable branch of `AutoBrightness::from_lux` is not taken.
#[test]
fn num_04_07_auto_brightness_all_lux() {
    let mut previous = 0u8;
    for lux in 0..=Lux::MAX_LX {
        let got = auto(lux);
        assert_eq!(u64::from(got), auto_oracle(lux), "lux {lux}");
        assert!((20..=80).contains(&got), "lux {lux}");
        assert!(got >= previous, "lux {lux}");
        previous = got;
    }
}

/// NUM-06: the division truncates (floor), it does not round to nearest:
/// 60 * 9 / 1000 = 0.54 -> 0, 60 * 25 / 1000 = 1.5 -> 1, 60 * 991 / 1000 =
/// 59.46 -> 59, 60 * 992 / 1000 = 59.52 -> 59.
#[test]
fn num_06_division_truncates() {
    assert_eq!(auto(9), 20);
    assert_eq!(auto(25), 21);
    assert_eq!(auto(991), 79);
    assert_eq!(auto(992), 79);
}
