//! Valid counterparts of the compile-fail cases: these must compile.

use kd_lighting_domain::{
    AutoBrightness, Brightness, Command, CommandId, FaultReason, LightingEvent, LightingState,
    Lux, OnBrightness, PendingCommand, RequestedMode,
};

fn main() {
    let b = Brightness::try_from(100u8).unwrap();
    let a = AutoBrightness::try_from(80u8).unwrap();
    let on = OnBrightness::try_from(b).unwrap();
    let id = CommandId::try_from(1u16).unwrap();
    let _ = Lux::try_from(100_000u32).unwrap();
    let modes = [
        RequestedMode::Off,
        RequestedMode::Manual(b),
        RequestedMode::Auto(a),
        RequestedMode::Fault(FaultReason::ActuatorNoResponse),
    ];
    let _ = modes.map(RequestedMode::target_output);
    let _ = [
        Command::NoChange,
        Command::Set { id, brightness: on },
        Command::Off { id },
    ];
    let _ = PendingCommand::new(id, Brightness::OFF);
    let _ = LightingEvent::ReqManual { brightness: 101 };
    let s = LightingState::initial();
    let _ = (s.mode(), s.confirmed_output(), s.pending(), s.last_lux(), s.next_command_id());
}
