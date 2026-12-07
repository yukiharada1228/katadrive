//! ADR-0008 TS-1 (supplementary to F1/F2): starting skips the configuration,
//! after which events could be handled without a configuration.
//! forbids: TS1-F1
//! expected-error: E0599

use kd_lighting_app::LightingProcedure;

fn main() {
    let _ = LightingProcedure::new().start(0);
}
