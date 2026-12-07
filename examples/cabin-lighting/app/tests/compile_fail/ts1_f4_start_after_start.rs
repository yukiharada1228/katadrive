//! ADR-0008 TS-1 F4: the procedure must not be started twice
//! (a running procedure has no `start`).
//! forbids: TS1-F4
//! expected-error: E0599

use kd_lighting_app::{DeadlineConfig, LightingProcedure};

fn main() {
    let running = LightingProcedure::new()
        .configure(DeadlineConfig::SPEC)
        .start(0);
    let _ = running.start(100);
}
