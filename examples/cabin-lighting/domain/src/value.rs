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
        // NUM-01: checked narrowing u32 -> u8; failure is OutOfRange.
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
/// [`AutoBrightness::from_lux`] converts ambient light with the formula of
/// lighting.md §5.2 (E07-03, `docs/domain/numeric-spec.md` NUM-04..NUM-07).
/// Its use in the decision is E08-02.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AutoBrightness(u8);

impl AutoBrightness {
    /// Lowest automatic brightness in percent.
    pub const MIN_PERCENT: u8 = 20;
    /// Highest automatic brightness in percent.
    pub const MAX_PERCENT: u8 = 80;
    /// Illuminance in lx from which the automatic brightness stays at
    /// [`Self::MAX_PERCENT`] (the `1000` of lighting.md §5.2).
    pub const KNEE_LX: u16 = 1000;
    /// Width of the automatic range in percent (the `60` of lighting.md §5.2).
    pub const SPAN_PERCENT: u16 = 60;

    /// Automatic brightness for an ambient light sample (lighting.md §5.2,
    /// LGT-002.4):
    ///
    /// `20 + floor(60 * min(lux, 1000) / 1000)`
    ///
    /// Integer arithmetic only; the division truncates (the only rounding of
    /// the example, UL-006). Every step is checked (`docs/domain/numeric-spec.md`
    /// NUM-04..NUM-07). For every [`Lux`] none of the checked steps fails:
    /// the capped illuminance is at most 1000, so the product is at most
    /// 60000 (fits `u16`), the quotient at most 60 and the sum at most 80.
    /// `tests/numeric.rs` confirms this for all 100001 values of [`Lux`].
    #[must_use]
    pub fn from_lux(lux: Lux) -> Self {
        // NUM-04: min(lux, 1000) with a checked narrowing u32 -> u16. A value
        // that does not fit u16 is at least 65536, i.e. above the knee, so
        // the Err arm is the cap itself, not a fallback.
        let capped = match u16::try_from(lux.get()) {
            Ok(v) if v < Self::KNEE_LX => v,
            _ => Self::KNEE_LX,
        };
        match Self::percent_for_capped(capped) {
            Some(a) => a,
            // Not reached for capped <= 1000 (all 1001 values are checked by
            // `tests/numeric.rs`). The value keeps the type invariant 20..=80.
            None => Self(Self::MAX_PERCENT),
        }
    }

    /// The formula for a capped illuminance (0..=1000), every step checked.
    fn percent_for_capped(capped: u16) -> Option<Self> {
        // NUM-05: 60 * capped, checked (at most 60000 for capped <= 1000).
        let scaled = Self::SPAN_PERCENT.checked_mul(capped)?;
        // NUM-06: floor(scaled / 1000), checked (divisor is a non-zero
        // constant). Integer division truncates: the rounding rule (UL-006).
        let step = scaled.checked_div(Self::KNEE_LX)?;
        // NUM-07: checked narrowing u16 -> u8 (at most 60).
        let step = u8::try_from(step).ok()?;
        // NUM-07: 20 + step, checked; the result goes through the range check
        // of TryFrom<u8> (20..=80).
        let percent = Self::MIN_PERCENT.checked_add(step)?;
        Self::try_from(percent).ok()
    }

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
            _ => Err(OutOfRange),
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
        // NUM-03: checked +1; 65535 + 1 is the specified wrap to 1, written
        // as an explicit branch instead of a modular add.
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
        // NUM-02: checked narrowing u32 -> u16; failure is OutOfRange.
        u16::try_from(raw)
            .map_err(|_| OutOfRange)
            .and_then(Self::try_from)
    }
}
