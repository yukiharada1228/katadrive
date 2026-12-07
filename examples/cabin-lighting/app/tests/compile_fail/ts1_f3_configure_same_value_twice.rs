//! ADR-0008 TS-1 F3: the configuration must not be applied twice
//! (`configure` consumes the unconfigured procedure).
//! forbids: TS1-F3
//! expected-error: E0382

use kd_lighting_app::{DeadlineConfig, LightingProcedure};

fn main() {
    let procedure = LightingProcedure::new();
    let _first = procedure.configure(DeadlineConfig::SPEC);
    let _second = procedure.configure(DeadlineConfig::SPEC);
}
