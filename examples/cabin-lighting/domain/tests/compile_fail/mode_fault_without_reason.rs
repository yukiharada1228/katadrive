//! LGT-001.2: FAULT always carries its reason.

use kd_lighting_domain::RequestedMode;

fn main() {
    let _: RequestedMode = RequestedMode::Fault;
}
