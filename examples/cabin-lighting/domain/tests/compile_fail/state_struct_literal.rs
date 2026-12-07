//! ADR-0008 S-8: a state cannot be assembled outside the crate.

use kd_lighting_domain::{CommandId, LightingState, RequestedMode};

fn main() {
    let _ = LightingState {
        mode: RequestedMode::Off,
        confirmed_output: None,
        pending: None,
        last_lux: None,
        next_command_id: CommandId::FIRST,
    };
}
