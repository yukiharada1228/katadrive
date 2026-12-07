//! ADR-0008 TS-1 F2: an event must not be handled before start (the origin
//! of the input deadline is not set yet).
//! forbids: TS1-F2
//! expected-error: E0599

use kd_lighting_app::{DeadlineConfig, LightingProcedure};
use kd_lighting_domain::LightingEvent;

fn main() {
    let mut configured = LightingProcedure::new().configure(DeadlineConfig::SPEC);
    configured.handle(LightingEvent::ReqOff, |s, _| (*s, ()));
}
