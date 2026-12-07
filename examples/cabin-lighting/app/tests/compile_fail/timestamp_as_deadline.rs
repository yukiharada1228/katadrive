// A point in time is not a duration: it cannot be used as a deadline.
use kd_lighting_app::time::{TimestampMs, expired_due};

fn main() {
    let origin = TimestampMs::from_ms(0);
    let now = TimestampMs::from_ms(500);
    let _ = expired_due(origin, TimestampMs::from_ms(500), now);
}
