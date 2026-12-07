//! Start-up procedure of the lighting control with typestate (ADR-0008 §6,
//! TS-1; Issue E08-03).
//!
//! The procedure is a straight line fixed by the composition root:
//!
//! ```text
//! LightingProcedure<Unconfigured> --configure(config)--> LightingProcedure<Configured>
//! LightingProcedure<Configured>   --start(now_ms)------> LightingProcedure<Running>
//! LightingProcedure<Running>      --handle(event, ..)--> (repeated)
//! ```
//!
//! The four operations forbidden by ADR-0008 TS-1 are not methods of the
//! wrong stage, so calling them is a compile error, and because `configure`
//! and `start` consume the procedure, a second call on the same value is a
//! compile error too (`tests/compile_fail/`):
//!
//! | ADR-0008 TS-1 forbidden operation | Why it does not compile |
//! |---|---|
//! | F1 handling an event before configuration | `handle` exists only on `LightingProcedure<Running>` |
//! | F2 handling an event before start | same |
//! | F3 applying the configuration twice | `configure` exists only on `LightingProcedure<Unconfigured>` and consumes it |
//! | F4 starting twice | `start` exists only on `LightingProcedure<Configured>` and consumes it |
//!
//! The stage types have private fields, so a `Running` stage cannot be built
//! without going through `configure` and `start`.
//!
//! Time is an argument (`now_ms`, a monotonic millisecond count supplied by
//! the adapter) and is never read here (ADR-0004 §4, DR-05).

use kd_lighting_domain::{LightingEvent, LightingState};

/// Validated deadline values of the lighting control (`lighting.md` §5.4).
///
/// The specification fixes T_IN = 500 ms and T_ACK = 200 ms
/// ([`DeadlineConfig::SPEC`]). Other values can be passed through
/// [`DeadlineConfig::try_new`], which rejects zero, because a zero deadline
/// would expire at its own origin. Vehicle variants of the configuration are
/// E07-04's subject and are not modelled here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeadlineConfig {
    input_ms: u32,
    ack_ms: u32,
}

/// Why a deadline configuration was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DeadlineConfigError {
    /// The input deadline T_IN was 0 ms.
    ZeroInputDeadline,
    /// The acknowledgement deadline T_ACK was 0 ms.
    ZeroAckDeadline,
}

impl DeadlineConfig {
    /// The values of the specification: T_IN = 500 ms, T_ACK = 200 ms.
    pub const SPEC: Self = Self {
        input_ms: 500,
        ack_ms: 200,
    };

    /// Checks and builds a configuration.
    ///
    /// # Errors
    ///
    /// Returns an error if either deadline is 0 ms.
    pub const fn try_new(input_ms: u32, ack_ms: u32) -> Result<Self, DeadlineConfigError> {
        if input_ms == 0 {
            return Err(DeadlineConfigError::ZeroInputDeadline);
        }
        if ack_ms == 0 {
            return Err(DeadlineConfigError::ZeroAckDeadline);
        }
        Ok(Self { input_ms, ack_ms })
    }

    /// Input deadline T_IN in milliseconds.
    #[must_use]
    pub const fn input_ms(self) -> u32 {
        self.input_ms
    }

    /// Acknowledgement deadline T_ACK in milliseconds.
    #[must_use]
    pub const fn ack_ms(self) -> u32 {
        self.ack_ms
    }
}

/// Stage: nothing has been set yet.
#[derive(Debug)]
pub struct Unconfigured {
    _private: (),
}

/// Stage: the deadline configuration has been checked and applied.
#[derive(Debug)]
pub struct Configured {
    config: DeadlineConfig,
}

/// Stage: started. The start time is the origin of the input deadline
/// (`lighting.md` §5.4), and the controller state exists from here on.
#[derive(Debug)]
pub struct Running {
    config: DeadlineConfig,
    started_at_ms: u64,
    state: LightingState,
}

/// The start-up procedure of the lighting control. The type parameter is the
/// stage: [`Unconfigured`], [`Configured`] or [`Running`].
///
/// Each stage has only the operations allowed in it (ADR-0008 §6, TS-1). The
/// value is deliberately neither `Clone` nor `Copy`: a copy would allow
/// configuring or starting the same procedure twice.
#[derive(Debug)]
#[must_use = "a dropped procedure stage cannot be continued"]
pub struct LightingProcedure<S> {
    stage: S,
}

impl LightingProcedure<Unconfigured> {
    /// A new procedure. The composition root creates it once.
    pub const fn new() -> Self {
        Self {
            stage: Unconfigured { _private: () },
        }
    }

    /// Applies the checked deadline configuration. Consumes the unconfigured
    /// procedure, so the configuration cannot be applied twice (TS-1 F3).
    pub const fn configure(self, config: DeadlineConfig) -> LightingProcedure<Configured> {
        LightingProcedure {
            stage: Configured { config },
        }
    }
}

impl Default for LightingProcedure<Unconfigured> {
    fn default() -> Self {
        Self::new()
    }
}

impl LightingProcedure<Configured> {
    /// The applied configuration.
    #[must_use]
    pub const fn config(&self) -> DeadlineConfig {
        self.stage.config
    }

    /// Starts the lighting control at `now_ms` with the initial state
    /// (`lighting.md` §4). `now_ms` becomes the origin of the input deadline.
    /// Consumes the configured procedure, so it cannot be started twice
    /// (TS-1 F4).
    pub const fn start(self, now_ms: u64) -> LightingProcedure<Running> {
        LightingProcedure {
            stage: Running {
                config: self.stage.config,
                started_at_ms: now_ms,
                state: LightingState::initial(),
            },
        }
    }
}

impl LightingProcedure<Running> {
    /// The applied configuration.
    #[must_use]
    pub const fn config(&self) -> DeadlineConfig {
        self.stage.config
    }

    /// The start time, i.e. the first origin of the input deadline.
    #[must_use]
    pub const fn started_at_ms(&self) -> u64 {
        self.stage.started_at_ms
    }

    /// The current controller state.
    #[must_use]
    pub const fn state(&self) -> &LightingState {
        &self.stage.state
    }

    /// Handles one event: passes the current state and the event to `step`,
    /// stores the next state it returns and gives back the rest of its
    /// result. Only available while running (TS-1 F1, F2).
    ///
    /// `step` is the decision of the domain. The decision function `decide`
    /// is E08-02's deliverable and was not merged when this was written, so
    /// the caller passes it in (the tests use a stub). Notifying the deadline
    /// monitor and executing the command (`lighting.md` §7.4) belong to
    /// E09-02 and the deadline monitor; ADR-0008 TS-2 was not adopted as a
    /// typestate (see the crate README).
    pub fn handle<R>(
        &mut self,
        event: LightingEvent,
        step: impl FnOnce(&LightingState, LightingEvent) -> (LightingState, R),
    ) -> R {
        let (next, out) = step(&self.stage.state, event);
        self.stage.state = next;
        out
    }
}
