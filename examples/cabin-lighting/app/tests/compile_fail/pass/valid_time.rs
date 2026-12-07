// Valid counterparts of the compile-fail cases.
use kd_lighting_app::time::{DurationMs, TimestampMs, expired_due};

fn main() {
    let origin = TimestampMs::from_ms(0);
    let now = TimestampMs::from_ms(500);
    let _ = expired_due(origin, DurationMs::INPUT_DEADLINE, now);
    let _ = now.elapsed_since(origin);
    let _ = origin.checked_add(DurationMs::INPUT_DEADLINE);
}
