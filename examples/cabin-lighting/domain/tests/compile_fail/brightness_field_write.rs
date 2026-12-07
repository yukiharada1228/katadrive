//! LGT-002.1: a checked brightness cannot be changed to 101 afterwards.

use kd_lighting_domain::Brightness;

fn main() {
    let mut b = Brightness::OFF;
    b.0 = 101;
}
