//! Checked values (lighting.md §2, §4, §5.2).
//!
//! Every type here is a newtype with a private field. Outside this module the
//! only way to obtain a value from a raw integer is `TryFrom`, which returns
//! [`OutOfRange`] for values outside the specified range. No constructor
//! rounds, wraps or saturates (LGT-002.2).

use core::fmt;
use core::num::{NonZeroU8, NonZeroU16};

/// A raw integer was outside the range of the value type.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutOfRange;

impl fmt::Display for OutOfRange {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("value out of range")
    }
}

impl core::error::Error for OutOfRange {}

/// Brightness in percent, 0..=100 (LGT-002.1). 0 means off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Brightness(u8);

impl Brightness {
    /// Highest valid brightness in percent.
    pub const MAX_PERCENT: u8 = 100;
    /// Brightness 0 (off).
    pub const OFF: Self = Self(0);

    /// The brightness in percent (0..=100).
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0
    }

    /// Whether this is 0 (off).
    #[must_use]
    pub const fn is_off(self) -> bool {
        self.0 == 0
    }
}

impl TryFrom<u8> for Brightness {
    type Error = OutOfRange;

    /// Accepts 0..=100 and rejects 101..=255 (LGT-002.1, LGT-002.2).
    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        if raw <= Self::MAX_PERCENT {
            Ok(Self(raw))
        } else {
            Err(OutOfRange)
        }
    }
}

impl TryFrom<u32> for Brightness {
    type Error = OutOfRange;

    /// Accepts 0..=100. Values from 256 upwards are rejected, not truncated
    /// modulo 256 (lighting.md §5.2).
    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        u8::try_from(raw)
            .map_err(|_| OutOfRange)
            .and_then(Self::try_from)
    }
}

impl From<Brightness> for u8 {
    fn from(b: Brightness) -> Self {
        b.0
    }
}

/// Automatic brightness, 20..=80 (lighting.md §4, §5.2): the parameter of
/// AUTO. A separate type so that AUTO cannot carry a brightness outside
/// 20..=80.
///
/// The conversion from ambient light is [`AutoBrightness::from_lux`]
/// (E08-02). Its arithmetic policy is provisional until E07-03.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AutoBrightness(u8);

impl AutoBrightness {
    /// Lowest automatic brightness in percent.
    pub const MIN_PERCENT: u8 = 20;
    /// Highest automatic brightness in percent.
    pub const MAX_PERCENT: u8 = 80;

    /// The brightness in percent (20..=80).
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0
    }

    /// The same value as a [`Brightness`].
    #[must_use]
    pub const fn brightness(self) -> Brightness {
        Brightness(self.0)
    }

    /// Lux at and above which the automatic brightness is the maximum.
    pub const SATURATION_LX: u32 = 1_000;

    /// Automatic brightness for the last ambient light (lighting.md §5.2):
    /// `20 + floor(60 * min(lux, 1000) / 1000)`, and 20 when no sample was
    /// received (`None`).
    ///
    /// Integer arithmetic only. `min(lux, 1000) * 60` is at most 60000, the
    /// quotient at most 60 and the result at most 80, so nothing overflows
    /// and the result is always within 20..=80 (LGT-002.4). The arithmetic
    /// policy (checked/wrapping operations) is provisional until E07-03.
    #[must_use]
    pub const fn from_lux(lux: Option<Lux>) -> Self {
        let lx = match lux {
            Some(l) => l.0,
            None => 0,
        };
        let clamped = if lx > Self::SATURATION_LX {
            Self::SATURATION_LX
        } else {
            lx
        };
        // 0..=60, so the narrowing below cannot lose information.
        let step = (60 * clamped) / Self::SATURATION_LX;
        #[allow(clippy::cast_possible_truncation)]
        let step = step as u8;
        Self(Self::MIN_PERCENT + step)
    }
}

impl TryFrom<u8> for AutoBrightness {
    type Error = OutOfRange;

    /// Accepts 20..=80.
    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        if (Self::MIN_PERCENT..=Self::MAX_PERCENT).contains(&raw) {
            Ok(Self(raw))
        } else {
            Err(OutOfRange)
        }
    }
}

impl TryFrom<Brightness> for AutoBrightness {
    type Error = OutOfRange;

    /// Accepts a brightness within 20..=80.
    fn try_from(b: Brightness) -> Result<Self, Self::Error> {
        Self::try_from(b.0)
    }
}

impl From<AutoBrightness> for Brightness {
    fn from(a: AutoBrightness) -> Self {
        a.brightness()
    }
}

/// Brightness of a SET command, 1..=100 (lighting.md §5.3: there is no SET
/// with brightness 0; switching off is the OFF command). ADR-0008 D-6.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OnBrightness(NonZeroU8);

impl OnBrightness {
    /// The brightness in percent (1..=100).
    #[must_use]
    pub const fn percent(self) -> u8 {
        self.0.get()
    }

    /// The same value as a [`Brightness`].
    #[must_use]
    pub const fn brightness(self) -> Brightness {
        Brightness(self.0.get())
    }
}

impl TryFrom<u8> for OnBrightness {
    type Error = OutOfRange;

    /// Accepts 1..=100. 0 (off) and 101..=255 are rejected.
    fn try_from(raw: u8) -> Result<Self, Self::Error> {
        match NonZeroU8::new(raw) {
            Some(n) if raw <= Brightness::MAX_PERCENT => Ok(Self(n)),
            Some(_) | None => Err(OutOfRange),
        }
    }
}

impl TryFrom<Brightness> for OnBrightness {
    type Error = OutOfRange;

    /// Accepts a brightness other than 0.
    fn try_from(b: Brightness) -> Result<Self, Self::Error> {
        Self::try_from(b.0)
    }
}

impl From<OnBrightness> for Brightness {
    fn from(o: OnBrightness) -> Self {
        o.brightness()
    }
}

/// Ambient light in lx, 0..=100000 (LGT-002.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lux(u32);

impl Lux {
    /// Highest valid illuminance in lx.
    pub const MAX_LX: u32 = 100_000;

    /// The illuminance in lx.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl TryFrom<u32> for Lux {
    type Error = OutOfRange;

    /// Accepts 0..=100000.
    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        if raw <= Self::MAX_LX {
            Ok(Self(raw))
        } else {
            Err(OutOfRange)
        }
    }
}

/// Command ID, 1..=65535. 0 is never issued and cannot be represented
/// (LGT-005.2, LGT-005.5, ADR-0008 S-5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CommandId(NonZeroU16);

impl CommandId {
    /// The first command ID (the initial "next command ID", lighting.md §4).
    pub const FIRST: Self = Self(NonZeroU16::MIN);
    /// The last command ID before wrapping to 1.
    pub const LAST: Self = Self(NonZeroU16::MAX);

    /// The ID as an integer (1..=65535).
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0.get()
    }

    /// The ID that follows this one: 65535 wraps to 1, never 0
    /// (LGT-005.2).
    #[must_use]
    pub const fn next(self) -> Self {
        match self.0.checked_add(1) {
            Some(n) => Self(n),
            None => Self::FIRST,
        }
    }
}

impl TryFrom<u16> for CommandId {
    type Error = OutOfRange;

    /// Rejects 0.
    fn try_from(raw: u16) -> Result<Self, Self::Error> {
        NonZeroU16::new(raw).map(Self).ok_or(OutOfRange)
    }
}

impl TryFrom<u32> for CommandId {
    type Error = OutOfRange;

    /// Rejects 0 and values from 65536 upwards. No truncation modulo 65536
    /// (lighting.md §5.2).
    fn try_from(raw: u32) -> Result<Self, Self::Error> {
        u16::try_from(raw)
            .map_err(|_| OutOfRange)
            .and_then(Self::try_from)
    }
}
