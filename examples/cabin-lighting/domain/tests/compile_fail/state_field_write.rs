//! ADR-0008 S-8: the requested mode of a state cannot be changed outside the crate.

use kd_lighting_domain::{LightingState, RequestedMode};

fn main() {
    let mut s = LightingState::initial();
    s.mode = RequestedMode::Off;
}
