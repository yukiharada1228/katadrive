//! ADR-0008 TS-1 F1: an event must not be handled before configuration.
//! forbids: TS1-F1
//! expected-error: E0599

use kd_lighting_app::LightingProcedure;
use kd_lighting_domain::LightingEvent;

fn main() {
    let mut procedure = LightingProcedure::new();
    procedure.handle(LightingEvent::ReqOff, |s, _| (*s, ()));
}
