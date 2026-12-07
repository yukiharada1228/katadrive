//! lighting.md §4: an automatic brightness of 90 (outside 20..=80) cannot be built.

use kd_lighting_domain::AutoBrightness;

fn main() {
    let _ = AutoBrightness(90);
}
