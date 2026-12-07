//! Time arithmetic: boundary values of every operation (E07-03; CORE-05,
//! LGT-004.2, lighting.md §5.2, §5.4).
//!
//! One test per operation ID of `docs/domain/numeric-spec.md` (NUM-08 ..
//! NUM-10), each with the lower and upper limit of the operation.

use kd_lighting_app::time::{DurationMs, TimeError, TimestampMs, expired_due};

fn t(ms: u64) -> TimestampMs {
    TimestampMs::from_ms(ms)
}

fn d(ms: u64) -> DurationMs {
    DurationMs::from_ms(ms)
}

/// NUM-08: now - origin. Lower limit: equal times give 0, one ms before the
/// origin is a reversal. Upper limit: 0 .. u64::MAX gives u64::MAX.
#[test]
fn num_08_elapsed_boundaries() {
    assert_eq!(t(0).elapsed_since(t(0)), Ok(d(0)));
    assert_eq!(t(1000).elapsed_since(t(1000)), Ok(d(0)));
    assert_eq!(t(999).elapsed_since(t(1000)), Err(TimeError::Reversed));
    assert_eq!(t(0).elapsed_since(t(u64::MAX)), Err(TimeError::Reversed));
    assert_eq!(t(u64::MAX).elapsed_since(t(0)), Ok(d(u64::MAX)));
    assert_eq!(t(u64::MAX).elapsed_since(t(u64::MAX)), Ok(d(0)));
}

/// NUM-09: origin + duration. Lower limit 0 + 0, upper limit exactly
/// u64::MAX, then one ms more is an overflow (no wrap to a small time).
#[test]
fn num_09_checked_add_boundaries() {
    assert_eq!(t(0).checked_add(d(0)), Ok(t(0)));
    assert_eq!(
        t(u64::MAX - 500).checked_add(DurationMs::INPUT_DEADLINE),
        Ok(t(u64::MAX))
    );
    assert_eq!(
        t(u64::MAX - 499).checked_add(DurationMs::INPUT_DEADLINE),
        Err(TimeError::Overflow)
    );
    assert_eq!(t(u64::MAX).checked_add(d(1)), Err(TimeError::Overflow));
    assert_eq!(t(u64::MAX).checked_add(d(0)), Ok(t(u64::MAX)));
}

/// NUM-10 (LGT-004.2): elapsed >= deadline. 499 ms has not reached the
/// input deadline, 500 ms has; 199/200 ms for the acknowledgement deadline;
/// the extremes 0 and u64::MAX.
#[test]
fn num_10_has_reached_boundaries() {
    assert!(!d(499).has_reached(DurationMs::INPUT_DEADLINE));
    assert!(d(500).has_reached(DurationMs::INPUT_DEADLINE));
    assert!(!d(199).has_reached(DurationMs::ACK_DEADLINE));
    assert!(d(200).has_reached(DurationMs::ACK_DEADLINE));
    assert!(d(0).has_reached(d(0)));
    assert!(!d(0).has_reached(d(1)));
    assert!(d(u64::MAX).has_reached(d(u64::MAX)));
}

/// NUM-08 .. NUM-10 combined: the due time is reported once the deadline
/// has expired, a reversal is an error, and at the top of the time range the
/// due time is exactly u64::MAX (no overflow when expired).
#[test]
fn num_08_10_expired_due_boundaries() {
    let input = DurationMs::INPUT_DEADLINE;
    assert_eq!(expired_due(t(0), input, t(499)), Ok(None));
    assert_eq!(expired_due(t(0), input, t(500)), Ok(Some(t(500))));
    assert_eq!(
        expired_due(t(1000), input, t(999)),
        Err(TimeError::Reversed)
    );
    assert_eq!(
        expired_due(t(u64::MAX - 500), input, t(u64::MAX)),
        Ok(Some(t(u64::MAX)))
    );
    assert_eq!(expired_due(t(u64::MAX - 499), input, t(u64::MAX)), Ok(None));
    assert_eq!(expired_due(t(u64::MAX), input, t(u64::MAX)), Ok(None));
}
