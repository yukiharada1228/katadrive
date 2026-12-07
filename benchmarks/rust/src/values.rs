//! Checked values of the lighting example (lighting.md §5.2).
//!
//! Each value is a newtype with a private field. The only way to build one
//! from a raw integer is `TryFrom`, which rejects out-of-range values instead
//! of rounding or saturating them (LGT-002.2).

use core::fmt;
use core::num::NonZeroU16;

/// A raw integer was outside the range of the value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutOfRange;

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("value out of range")
    }
}

/// Brightness in percent, 0..=100 (LGT-002.1). 0 means off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Brightness(u8);

impl Brightness {
    /// Highest valid brightness.
    pub const MAX_PERCENT: u8 = 100;
    /// Brightness 0 (off).
    pub const OFF: Self = Self(0);

    /// The brightness in percent.
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0
    }

    /// Whether this is 0 (off).
    #[must_use]
    pub const fn is_off(self) -> bool {
        self.0 == 0
    }

    /// Automatic brightness from ambient light (lighting.md §5.2):
    /// `20 + floor(60 * min(lux, 1000) / 1000)`, always within 20..=80
    /// (LGT-002.4). `None` (no sample received) counts as 0 lx.
    #[must_use]
    pub fn auto_from(lux: Option<Lux>) -> Self {
        let lx = lux.map_or(0, Lux::get).min(1000);
        // lx <= 1000, so 60 * lx <= 60000 and the quotient is at most 60.
        let step = u8::try_from(60 * lx / 1000).unwrap_or(60);
        Self(20 + step)
    }
}

impl TryFrom<u32> for Brightness {
    type Error = OutOfRange;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        match u8::try_from(raw) {
            Ok(p) if p <= Self::MAX_PERCENT => Ok(Self(p)),
            _ => Err(OutOfRange),
        }
    }
}

/// Ambient light in lx, 0..=100000 (LGT-002.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lux(u32);

impl Lux {
    /// Highest valid illuminance.
    pub const MAX_LX: u32 = 100_000;

    /// The illuminance in lx.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for Lux {
    type Error = OutOfRange;

    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        if raw <= Self::MAX_LX {
            Ok(Self(raw))
        } else {
            Err(OutOfRange)
        }
    }
}

/// Command ID, 1..=65535. 0 means "no command" and is never issued
/// (LGT-005.2, LGT-005.5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(NonZeroU16);

impl CommandId {
    /// The first command ID (the initial "next command ID", lighting.md §4).
    pub const FIRST: Self = Self(NonZeroU16::MIN);
    /// The last command ID before wrapping to 1.
    pub const LAST: Self = Self(NonZeroU16::MAX);

    /// The ID as an integer.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0.get()
    }

    /// The ID that follows this one: 65535 wraps to 1, never 0.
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

    /// 0 and values from 65536 upwards are rejected. No truncation modulo
    /// 65536 (lighting.md §5.2).
    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        u16::try_from(raw)
            .ok()
            .and_then(NonZeroU16::new)
            .map(Self)
            .ok_or(OutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brightness_range() {
        assert_eq!(Brightness::try_from(0).map(Brightness::percent), Ok(0));
        assert_eq!(Brightness::try_from(100).map(Brightness::percent), Ok(100));
        assert_eq!(Brightness::try_from(101), Err(OutOfRange));
        assert_eq!(Brightness::try_from(356), Err(OutOfRange));
    }

    #[test]
    fn command_id_wraps_to_one() {
        assert_eq!(CommandId::LAST.next(), CommandId::FIRST);
        assert_eq!(CommandId::FIRST.next().get(), 2);
    }
}
