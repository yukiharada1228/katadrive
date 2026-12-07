//! LGT-001.2: OFF has no parameter.

use kd_lighting_domain::{Brightness, RequestedMode};

fn main() {
    let _ = RequestedMode::Off(Brightness::OFF);
}
