// Sketch for the ADR-0008 TS-2 comparison (E08-03). Not product code.
// One event: decide -> notify the deadline monitor -> execute the command,
// as one ordinary function. Stub types stand in for the domain.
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

#[must_use]
fn decide(event: u8) -> Decision {
    Decision {
        is_error: event > 8,
        command_id: None,
    }
}

/// The order is fixed in this one function; callers cannot reorder it.
pub fn process(event: u8, monitor: &mut Monitor, output: &mut Output, now_ms: u64) {
    let d = decide(event);
    monitor.notify(now_ms, d);
    output.execute(d);
}
