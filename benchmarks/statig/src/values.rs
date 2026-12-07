//! Validated value types (lighting.md §2, §5.2; LGT-002, LGT-005).
//!
//! Each type can only be built through `TryFrom<u32>` (or a constant), so a
//! value outside the specified range cannot exist. Nothing is rounded,
//! saturated or truncated (LGT-002.2, LGT-005.5).

use core::num::NonZeroU16;

/// The raw value was outside the range of the target type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OutOfRange;

/// Brightness in percent, 0..=100 (0 means off).
///
/// The field is private, so a value can only come from `TryFrom` or a constant:
///
/// ```compile_fail
/// let _ = lighting_statig::Brightness(200);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Brightness(u8);

impl Brightness {
    /// Brightness 0 (off).
    pub const OFF: Self = Self(0);
    /// Largest valid brightness.
    pub const MAX: Self = Self(100);

    /// The value in percent.
    #[must_use]
    pub const fn get(self) -> u8 {
        self.0
    }

    /// `true` for brightness 0.
    #[must_use]
    pub const fn is_off(self) -> bool {
        self.0 == 0
    }
}

impl TryFrom<u32> for Brightness {
    type Error = OutOfRange;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        match u8::try_from(raw) {
            Ok(b) if b <= Self::MAX.0 => Ok(Self(b)),
            _ => Err(OutOfRange),
        }
    }
}

/// Ambient light sample in lx, 0..=100000.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lux(u32);

impl Lux {
    /// Largest valid illuminance.
    pub const MAX: Self = Self(100_000);

    /// The value in lx.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for Lux {
    type Error = OutOfRange;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        if raw <= Self::MAX.0 {
            Ok(Self(raw))
        } else {
            Err(OutOfRange)
        }
    }
}

/// Command identifier, 1..=65535 (0 is never used; LGT-005.2, LGT-005.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(NonZeroU16);

impl CommandId {
    /// The first identifier (initial value of the next command id, §4).
    pub const FIRST: Self = Self(NonZeroU16::MIN);

    /// The value.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0.get()
    }

    /// The identifier after `self`: 65535 is followed by 1 (§5.3).
    #[must_use]
    pub const fn next(self) -> Self {
        match self.0.checked_add(1) {
            Some(n) => Self(n),
            None => Self::FIRST,
        }
    }
}

impl TryFrom<u32> for CommandId {
    type Error = OutOfRange;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        u16::try_from(raw)
            .ok()
            .and_then(NonZeroU16::new)
            .map(Self)
            .ok_or(OutOfRange)
    }
}

/// Automatic brightness from the last ambient light (§5.2):
/// `20 + floor(60 * min(lux, 1000) / 1000)`; no sample yet counts as 0 lx.
///
/// # Panics
///
/// Never: the result is always 20..=80.
#[must_use]
pub fn auto_brightness(last_lux: Option<Lux>) -> Brightness {
    let lux = last_lux.map_or(0, Lux::get).min(1000);
    // lux <= 1000, so the quotient is 0..=60 and the sum 20..=80.
    let level = 20 + 60 * lux / 1000;
    Brightness(u8::try_from(level).expect("20..=80 fits in u8"))
}
