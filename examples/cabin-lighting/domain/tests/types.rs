//! Sum and product types (E07-02; LGT-001, LGT-005.1, CORE-02).

use kd_lighting_domain::{
    AutoBrightness, Brightness, Command, CommandId, FaultReason, LightingEvent, LightingState,
    OnBrightness, PendingCommand, RequestedMode,
};

fn b(raw: u8) -> Brightness {
    Brightness::try_from(raw).expect("valid brightness")
}

/// lighting.md §4: the initial state.
#[test]
fn initial_state() {
    let s = LightingState::initial();
    assert_eq!(s.mode(), RequestedMode::Off);
    assert_eq!(s.confirmed_output(), None);
    assert_eq!(s.pending(), None);
    assert_eq!(s.last_lux(), None);
    assert_eq!(s.next_command_id(), CommandId::FIRST);
    assert_eq!(s.next_command_id().get(), 1);
    assert_eq!(LightingState::default(), s);
}

/// LGT-001.1, LGT-001.2: each mode carries its own parameter, and the
/// target output is 0 for OFF and FAULT.
#[test]
fn lgt_001_mode_parameters_and_target_output() {
    assert_eq!(RequestedMode::Off.target_output(), Brightness::OFF);
    for reason in [FaultReason::ActuatorFailed, FaultReason::ActuatorNoResponse] {
        assert_eq!(
            RequestedMode::Fault(reason).target_output(),
            Brightness::OFF
        );
    }
    for raw in 0..=100 {
        assert_eq!(RequestedMode::Manual(b(raw)).target_output(), b(raw));
    }
    for raw in 20..=80 {
        let a = AutoBrightness::try_from(raw).expect("valid auto brightness");
        assert_eq!(RequestedMode::Auto(a).target_output(), b(raw));
    }
}

/// LGT-001.1: the four modes are distinct values (exactly one at a time).
#[test]
fn lgt_001_modes_are_exclusive() {
    let a = AutoBrightness::try_from(50).expect("valid auto brightness");
    let modes = [
        RequestedMode::Off,
        RequestedMode::Manual(b(50)),
        RequestedMode::Auto(a),
        RequestedMode::Fault(FaultReason::ActuatorFailed),
    ];
    for (i, x) in modes.iter().enumerate() {
        for (j, y) in modes.iter().enumerate() {
            assert_eq!(i == j, x == y);
        }
    }
}

/// ADR-0008 S-4: the pending command keeps its ID and target brightness
/// (0 for OFF).
#[test]
fn pending_command_keeps_id_and_target() {
    let id = CommandId::try_from(7u16).expect("valid id");
    let p = PendingCommand::new(id, Brightness::OFF);
    assert_eq!(p.id(), id);
    assert_eq!(p.brightness(), Brightness::OFF);
}

/// ADR-0008 D-6: SET carries 1..=100, OFF carries only an ID.
#[test]
fn command_variants() {
    let id = CommandId::FIRST;
    let on = OnBrightness::try_from(1).expect("valid on brightness");
    let set = Command::Set { id, brightness: on };
    assert_ne!(set, Command::Off { id });
    assert_ne!(set, Command::NoChange);
    if let Command::Set { brightness, .. } = set {
        assert!(!brightness.brightness().is_off());
    }
}

/// ADR-0008 E-1: events can carry out-of-range values, so that the decision
/// function (E08-02) can answer them with ERROR.
#[test]
fn events_carry_unchecked_values() {
    let events = [
        (LightingEvent::ReqManual { brightness: 101 }, 101),
        (LightingEvent::Sample { lux: 100_001 }, 100_001),
        (LightingEvent::AckOk { command_id: 0 }, 0),
        (LightingEvent::AckFail { command_id: 65_536 }, 65_536),
        (
            LightingEvent::AckTimeout {
                command_id: u32::MAX,
            },
            u32::MAX,
        ),
    ];
    for (event, raw) in events {
        let carried = match event {
            LightingEvent::ReqManual { brightness } => brightness,
            LightingEvent::Sample { lux } => lux,
            LightingEvent::AckOk { command_id }
            | LightingEvent::AckFail { command_id }
            | LightingEvent::AckTimeout { command_id } => command_id,
            LightingEvent::ReqOff
            | LightingEvent::ReqAuto
            | LightingEvent::InputTimeout
            | LightingEvent::Reset => unreachable!("event without a value"),
        };
        assert_eq!(carried, raw);
    }
    assert_ne!(LightingEvent::ReqOff, LightingEvent::Reset);
}
