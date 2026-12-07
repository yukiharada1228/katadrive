//! LGT-002.3: an illuminance above 100000 cannot be built.

use kd_lighting_domain::Lux;

fn main() {
    let _ = Lux(100_001);
}
