//! ADR-0008 TS-1 F4: the procedure must not be started twice
//! (`start` consumes the configured procedure).
//! forbids: TS1-F4
//! expected-error: E0382

use kd_lighting_app::{DeadlineConfig, LightingProcedure};

fn main() {
    let configured = LightingProcedure::new().configure(DeadlineConfig::SPEC);
    let _first = configured.start(0);
    let _second = configured.start(100);
}
