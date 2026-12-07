//! LGT-002.1: MANUAL takes a checked brightness, not a raw integer such as 101.

use kd_lighting_domain::RequestedMode;

fn main() {
    let _ = RequestedMode::Manual(101);
}
