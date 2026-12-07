// Sketch for the ADR-0008 TS-2 comparison (E08-03). Not product code.
// One event: decide -> notify the deadline monitor -> execute the command,
// with the order expressed as typestate. Stub types stand in for the domain.
#![no_std]
#![forbid(unsafe_code)]

#[derive(Clone, Copy)]
pub struct Decision {
    pub is_error: bool,
    pub command_id: Option<u16>,
}

pub struct Monitor {
    pub notified: u32,
}

impl Monitor {
    pub fn notify(&mut self, _now_ms: u64, _d: Decision) {
        self.notified += 1;
    }
}

pub struct Output {
    pub executed: u32,
}

impl Output {
    pub fn execute(&mut self, _d: Decision) {
        self.executed += 1;
    }
}

pub struct Idle;
pub struct Decided(Decision);
pub struct Notified(Decision);

#[must_use]
pub struct EventStep<S> {
    stage: S,
}

impl EventStep<Idle> {
    pub fn decide(self, event: u8) -> EventStep<Decided> {
        let d = Decision {
            is_error: event > 8,
            command_id: None,
        };
        EventStep { stage: Decided(d) }
    }
}

impl EventStep<Decided> {
    pub fn notify(self, monitor: &mut Monitor, now_ms: u64) -> EventStep<Notified> {
        monitor.notify(now_ms, self.stage.0);
        EventStep {
            stage: Notified(self.stage.0),
        }
    }
}

impl EventStep<Notified> {
    pub fn execute(self, output: &mut Output) -> EventStep<Idle> {
        output.execute(self.stage.0);
        EventStep { stage: Idle }
    }
}

/// The only way to get an idle step is from the controller that owns it.
pub struct Controller {
    step: Option<EventStep<Idle>>,
}

impl Controller {
    pub fn new() -> Self {
        Self {
            step: Some(EventStep { stage: Idle }),
        }
    }

    pub fn process(&mut self, event: u8, monitor: &mut Monitor, output: &mut Output, now_ms: u64) {
        let step = self.step.take().expect("step returned by the previous event");
        let step = step.decide(event).notify(monitor, now_ms).execute(output);
        self.step = Some(step);
    }
}
