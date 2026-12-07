//! Time values in milliseconds for the deadline monitor (E07-03; CORE-05,
//! lighting.md §5.2, §5.4).
//!
//! Time belongs to the deadline monitor (BC-DL), whose logic lives in the
//! `application` layer with time passed as an argument (ADR-0004 §7). The
//! lighting control (`kd-lighting-domain`) never receives time (INV-16).
//! This module only defines the two units and their checked arithmetic
//! (`docs/domain/numeric-spec.md` NUM-08..NUM-10). The monitor itself is not
//! part of E07-03.
//!
//! * [`TimestampMs`]: a point in time, a monotonic count of ms.
//! * [`DurationMs`]: a length of time in ms (elapsed time, deadline).
//!
//! The two are different types, so a point in time cannot be used as a
//! deadline or the other way round, and there are no `+`/`-` operators: the
//! only arithmetic is the checked methods below, which return an error
//! instead of wrapping.

use core::fmt;

/// A point in time: a monotonic count of milliseconds (lighting.md §5.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TimestampMs(u64);

/// A length of time in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DurationMs(u64);

/// Why a time calculation has no result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimeError {
    /// The later time is before the origin: time went backwards. lighting.md
    /// §5.2 makes this an input error of the deadline monitor, which then
    /// generates no expiry.
    Reversed,
    /// The result does not fit the 64-bit millisecond count.
    Overflow,
}

impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Reversed => "time went backwards",
            Self::Overflow => "time out of range",
        })
    }
}

impl core::error::Error for TimeError {}

impl TimestampMs {
    /// A point in time from a millisecond count.
    #[must_use]
    pub const fn from_ms(ms: u64) -> Self {
        Self(ms)
    }

    /// The millisecond count.
    #[must_use]
    pub const fn ms(self) -> u64 {
        self.0
    }

    /// Elapsed time from `origin` to `self` (UL-135).
    ///
    /// # Errors
    ///
    /// [`TimeError::Reversed`] when `self` is before `origin`.
    pub const fn elapsed_since(self, origin: Self) -> Result<DurationMs, TimeError> {
        // NUM-08: checked subtraction; a negative result is a time reversal.
        match self.0.checked_sub(origin.0) {
            Some(d) => Ok(DurationMs(d)),
            None => Err(TimeError::Reversed),
        }
    }

    /// The point in time `duration` after `self` (for example the due time
    /// of a deadline).
    ///
    /// # Errors
    ///
    /// [`TimeError::Overflow`] when the result exceeds `u64::MAX` ms.
    pub const fn checked_add(self, duration: DurationMs) -> Result<Self, TimeError> {
        // NUM-09: checked addition; no wrap to a small time.
        match self.0.checked_add(duration.0) {
            Some(t) => Ok(Self(t)),
            None => Err(TimeError::Overflow),
        }
    }
}

impl DurationMs {
    /// The input deadline T_IN, 500 ms (lighting.md §5.4, provisional value).
    pub const INPUT_DEADLINE: Self = Self(500);
    /// The acknowledgement deadline T_ACK, 200 ms (lighting.md §5.4,
    /// provisional value).
    pub const ACK_DEADLINE: Self = Self(200);

    /// A duration from a millisecond count.
    #[must_use]
    pub const fn from_ms(ms: u64) -> Self {
        Self(ms)
    }

    /// The millisecond count.
    #[must_use]
    pub const fn ms(self) -> u64 {
        self.0
    }

    /// Whether this elapsed time has reached `deadline` (`elapsed >=
    /// deadline`, lighting.md §5.4: 499 ms has not, 500 ms has).
    #[must_use]
    pub const fn has_reached(self, deadline: Self) -> bool {
        // NUM-10: comparison only, no arithmetic.
        self.0 >= deadline.0
    }
}

/// The due time of a deadline that started at `origin`, if it has expired at
/// `now`: `Some(origin + deadline)` when `now - origin >= deadline`,
/// otherwise `None`.
///
/// # Errors
///
/// [`TimeError::Reversed`] when `now` is before `origin`.
/// [`TimeError::Overflow`] when `origin + deadline` exceeds `u64::MAX`. This
/// cannot happen once the deadline has expired (`origin + deadline <= now`),
/// but the addition is still checked (NUM-09).
pub const fn expired_due(
    origin: TimestampMs,
    deadline: DurationMs,
    now: TimestampMs,
) -> Result<Option<TimestampMs>, TimeError> {
    let elapsed = match now.elapsed_since(origin) {
        Ok(e) => e,
        Err(e) => return Err(e),
    };
    if !elapsed.has_reached(deadline) {
        return Ok(None);
    }
    // NUM-09: checked addition (cannot fail here because origin + deadline
    // <= now, but the error is still propagated).
    match origin.checked_add(deadline) {
        Ok(due) => Ok(Some(due)),
        Err(e) => Err(e),
    }
}
