//! ADR-0008 TS-1 F4 (supplementary): a configured procedure cannot be
//! duplicated to start it twice (it is not `Clone`).
//! forbids: TS1-F4
//! expected-error: E0599

use kd_lighting_app::{DeadlineConfig, LightingProcedure};

fn main() {
    let configured = LightingProcedure::new().configure(DeadlineConfig::SPEC);
    let copy = configured.clone();
    let _first = configured.start(0);
    let _second = copy.start(100);
}
