// There is no `-` on time values: only the checked `elapsed_since`.
use kd_lighting_app::time::TimestampMs;

fn main() {
    let _ = TimestampMs::from_ms(500) - TimestampMs::from_ms(0);
}
