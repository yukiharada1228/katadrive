//! Application shell with an output port (trait dispatch probe).

use crate::domain::{Command, Event, Mode, decide};

/// Output port owned by the application.
pub trait OutputPort {
    fn apply(&mut self, command: &Command);
}

/// Adapter that records the last output level.
pub struct RecordingPort {
    pub last: Option<u8>,
}

impl OutputPort for RecordingPort {
    fn apply(&mut self, command: &Command) {
        self.last = match command {
            Command::NoChange => self.last,
            Command::Set(level) => Some(level.get()),
            Command::Off => Some(0),
        };
    }
}

/// Adapter that drops every command.
pub struct NullPort;

impl OutputPort for NullPort {
    fn apply(&mut self, _command: &Command) {}
}

/// One step: decide, then hand the command to whichever port is plugged in.
pub fn step(port: &mut dyn OutputPort, state: Mode, event: Event) -> Mode {
    let decision = decide(state, event);
    port.apply(&decision.command);
    decision.next
}
