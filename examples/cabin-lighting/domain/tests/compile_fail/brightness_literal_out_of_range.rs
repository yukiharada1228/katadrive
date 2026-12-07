//! LGT-002.1: a brightness of 101 cannot be built from the private field.

use kd_lighting_domain::Brightness;

fn main() {
    let _ = Brightness(101);
}
