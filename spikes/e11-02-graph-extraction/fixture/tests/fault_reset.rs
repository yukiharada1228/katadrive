use lighting_standin::domain::{Command, Event, FaultReason, Mode, decide};

/// Verifies: LGT-003
#[test]
fn fault_reset_returns_off() {
    let d = decide(Mode::Fault(FaultReason::ActuatorFailed), Event::Reset);
    assert_eq!(d.next, Mode::Off);
    assert_eq!(d.command, Command::Off);
}

/// Verifies: LGT-003
#[test]
fn fault_rejects_manual_request() {
    let state = Mode::Fault(FaultReason::ActuatorNoResponse);
    let d = decide(state, Event::RequestManual(50));
    assert_eq!(d.next, state);
    assert_eq!(d.command, Command::NoChange);
}
