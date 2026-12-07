//! ADR-0008 TS-1 (supplementary to F1/F2): a running stage cannot be built
//! directly, bypassing `configure` and `start`.
//! forbids: TS1-F1, TS1-F2
//! expected-error: E0451

use kd_lighting_app::{DeadlineConfig, Running};
use kd_lighting_domain::LightingState;

fn main() {
    let _ = Running {
        config: DeadlineConfig::SPEC,
        started_at_ms: 0,
        state: LightingState::initial(),
    };
}
