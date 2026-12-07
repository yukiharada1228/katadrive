// A duration is not a point in time: elapsed time needs a timestamp origin.
use kd_lighting_app::time::{DurationMs, TimestampMs};

fn main() {
    let now = TimestampMs::from_ms(500);
    let _ = now.elapsed_since(DurationMs::INPUT_DEADLINE);
}
