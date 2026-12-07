// There is no `+` on time values: only the checked `checked_add`.
use kd_lighting_app::time::{DurationMs, TimestampMs};

fn main() {
    let _ = TimestampMs::from_ms(0) + DurationMs::INPUT_DEADLINE;
}
