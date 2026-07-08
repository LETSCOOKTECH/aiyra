//! Runtime State System
//!
//! Distinct from Lifecycle (where a runtime is in the platform), State defines 
//! what the runtime execution loop is currently doing (Running, Paused, Checkpoint, etc.).

use serde::{Deserialize, Serialize};

/// The internal execution state of the Runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeState {
    /// Actively processing work.
    Running,
    /// Execution paused, waiting to resume.
    Paused,
    /// Currently taking a persistent snapshot of internal memory.
    Checkpointing,
    /// Loading a snapshot into memory.
    Restoring,
    /// Handling a localized fault/error without shutting down.
    Recovering,
    /// A fatal fault has occurred.
    Faulted,
}

/// Exposes the current execution state of a runtime.
pub trait StateManager: Send + Sync {
    /// Returns the current execution state.
    fn current_state(&self) -> RuntimeState;
    
    /// Requests a state transition. Returns false if the transition is invalid.
    fn request_transition(&self, next_state: RuntimeState) -> bool;
}
