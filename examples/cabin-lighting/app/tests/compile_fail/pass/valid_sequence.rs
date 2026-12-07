//! Valid counterpart of the compile-fail cases: the allowed order compiles,
//! using the same calls as the cases (so a case fails because of the order,
//! not because of an unrelated mistake).

use kd_lighting_app::{DeadlineConfig, LightingProcedure};
use kd_lighting_domain::{LightingEvent, LightingState};

fn main() {
    let procedure = LightingProcedure::new();
    let configured = procedure.configure(DeadlineConfig::SPEC);
    let _ = configured.config();
    let mut running = configured.start(0);
    running.handle(LightingEvent::ReqOff, |s, _| (*s, ()));
    let _: &LightingState = running.state();
    let _ = (running.config(), running.started_at_ms());
}
