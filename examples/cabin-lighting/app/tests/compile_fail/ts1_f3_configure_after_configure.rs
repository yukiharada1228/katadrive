//! ADR-0008 TS-1 F3: the configuration must not be applied twice
//! (a configured procedure has no `configure`).
//! forbids: TS1-F3
//! expected-error: E0599

use kd_lighting_app::{DeadlineConfig, LightingProcedure};

fn main() {
    let configured = LightingProcedure::new().configure(DeadlineConfig::SPEC);
    let _ = configured.configure(DeadlineConfig::SPEC);
}
