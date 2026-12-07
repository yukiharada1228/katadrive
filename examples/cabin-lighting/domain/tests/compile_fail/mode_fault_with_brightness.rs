//! LGT-001.2: the parameter of FAULT is a fault reason, not a brightness.

use kd_lighting_domain::{Brightness, RequestedMode};

fn main() {
    let _ = RequestedMode::Fault(Brightness::OFF);
}
