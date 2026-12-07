//! Typed domain core (stand-in).

// Macro probe: the FaultReason enum and its variants exist only after
// macro expansion.
macro_rules! fault_reasons {
    ($($name:ident = $code:expr),* $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum FaultReason { $($name),* }

        impl FaultReason {
            pub const fn code(self) -> u8 {
                match self { $(FaultReason::$name => $code),* }
            }
        }
    };
}

fault_reasons! { ActuatorFailed = 1, ActuatorNoResponse = 2 }

/// Brightness in percent (0..=100).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brightness(u8);

#[derive(Debug, PartialEq, Eq)]
pub struct InvalidBrightness;

impl TryFrom<u8> for Brightness {
    type Error = InvalidBrightness;

    fn try_from(value: u8) -> Result<Self, Self::Error> {
        if value <= 100 {
            Ok(Brightness(value))
        } else {
            Err(InvalidBrightness)
        }
    }
}

impl Brightness {
    pub const fn get(self) -> u8 {
        self.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Off,
    Manual(Brightness),
    Auto(Brightness),
    Fault(FaultReason),
    // cfg/features probe: exists only with `--features welcome`.
    #[cfg(feature = "welcome")]
    Welcome(Brightness),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    RequestOff,
    RequestManual(u8),
    InputTimeout,
    AckFail,
    Reset,
    #[cfg(feature = "welcome")]
    RequestWelcome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    NoChange,
    Set(Brightness),
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decision {
    pub next: Mode,
    pub command: Command,
}

const fn keep(state: Mode) -> Decision {
    Decision {
        next: state,
        command: Command::NoChange,
    }
}

const fn to_off() -> Decision {
    Decision {
        next: Mode::Off,
        command: Command::Off,
    }
}

/// Pure transition function.
///
/// Requirement: LGT-003
pub fn decide(state: Mode, event: Event) -> Decision {
    match (state, event) {
        // @req LGT-003: normal requests are rejected while in Fault.
        (Mode::Fault(reason), Event::RequestManual(_)) => keep(Mode::Fault(reason)),
        (Mode::Fault(_), Event::Reset) => to_off(),
        (_, Event::AckFail) => Decision {
            next: Mode::Fault(FaultReason::ActuatorFailed),
            command: Command::Off,
        },
        (_, Event::InputTimeout) => to_off(),
        (_, Event::RequestOff) => to_off(),
        (current, Event::RequestManual(raw)) => match Brightness::try_from(raw) {
            Ok(level) => Decision {
                next: Mode::Manual(level),
                command: Command::Set(level),
            },
            Err(_) => keep(current),
        },
        #[cfg(feature = "welcome")]
        (Mode::Off, Event::RequestWelcome) => {
            let level = Brightness(30);
            Decision {
                next: Mode::Welcome(level),
                command: Command::Set(level),
            }
        }
        #[cfg(feature = "welcome")]
        (current, Event::RequestWelcome) => keep(current),
        (current, Event::Reset) => keep(current),
    }
}
