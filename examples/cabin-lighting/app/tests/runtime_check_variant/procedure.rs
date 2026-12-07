//! Comparison variant (E08-03): the same start-up procedure as
//! `src/procedure.rs`, with the order checked at run time instead of by
//! types. It is compiled and tested only from `tests/runtime_check.rs` and is
//! not part of the library (ADR-0005 §8.3 E-1: the version without the
//! abstraction, written in ordinary Rust).
//!
//! The deadline configuration type is reused from the library so that only
//! the order check differs.

use kd_lighting_app::DeadlineConfig;
use kd_lighting_domain::{LightingEvent, LightingState};

/// An operation called in a stage that does not allow it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceError {
    /// TS-1 F1: event before configuration.
    NotConfigured,
    /// TS-1 F2: event before start.
    NotStarted,
    /// TS-1 F3: configuration applied twice.
    AlreadyConfigured,
    /// TS-1 F4: started twice.
    AlreadyStarted,
}

#[derive(Debug)]
enum Stage {
    Unconfigured,
    Configured {
        config: DeadlineConfig,
    },
    Running {
        config: DeadlineConfig,
        started_at_ms: u64,
        state: LightingState,
    },
}

/// The start-up procedure with a run-time stage.
#[derive(Debug)]
pub struct CheckedProcedure {
    stage: Stage,
}

impl CheckedProcedure {
    pub const fn new() -> Self {
        Self {
            stage: Stage::Unconfigured,
        }
    }

    pub fn configure(&mut self, config: DeadlineConfig) -> Result<(), SequenceError> {
        match self.stage {
            Stage::Unconfigured => {
                self.stage = Stage::Configured { config };
                Ok(())
            }
            Stage::Configured { .. } | Stage::Running { .. } => {
                Err(SequenceError::AlreadyConfigured)
            }
        }
    }

    pub fn start(&mut self, now_ms: u64) -> Result<(), SequenceError> {
        match self.stage {
            Stage::Unconfigured => Err(SequenceError::NotConfigured),
            Stage::Configured { config } => {
                self.stage = Stage::Running {
                    config,
                    started_at_ms: now_ms,
                    state: LightingState::initial(),
                };
                Ok(())
            }
            Stage::Running { .. } => Err(SequenceError::AlreadyStarted),
        }
    }

    pub fn started_at_ms(&self) -> Result<u64, SequenceError> {
        match self.stage {
            Stage::Unconfigured => Err(SequenceError::NotConfigured),
            Stage::Configured { .. } => Err(SequenceError::NotStarted),
            Stage::Running { started_at_ms, .. } => Ok(started_at_ms),
        }
    }

    pub fn config(&self) -> Result<DeadlineConfig, SequenceError> {
        match self.stage {
            Stage::Unconfigured => Err(SequenceError::NotConfigured),
            Stage::Configured { config } | Stage::Running { config, .. } => Ok(config),
        }
    }

    pub fn state(&self) -> Result<&LightingState, SequenceError> {
        match &self.stage {
            Stage::Unconfigured => Err(SequenceError::NotConfigured),
            Stage::Configured { .. } => Err(SequenceError::NotStarted),
            Stage::Running { state, .. } => Ok(state),
        }
    }

    pub fn handle<R>(
        &mut self,
        event: LightingEvent,
        step: impl FnOnce(&LightingState, LightingEvent) -> (LightingState, R),
    ) -> Result<R, SequenceError> {
        match &mut self.stage {
            Stage::Unconfigured => Err(SequenceError::NotConfigured),
            Stage::Configured { .. } => Err(SequenceError::NotStarted),
            Stage::Running { state, .. } => {
                let (next, out) = step(state, event);
                *state = next;
                Ok(out)
            }
        }
    }
}
