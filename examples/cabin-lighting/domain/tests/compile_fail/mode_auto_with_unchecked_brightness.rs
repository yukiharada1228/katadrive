//! lighting.md §4: AUTO takes an automatic brightness (20..=80); a brightness of 90 is a different type.

use kd_lighting_domain::{Brightness, RequestedMode};

fn main() {
    let b = Brightness::try_from(90u8).unwrap();
    let _ = RequestedMode::Auto(b);
}
