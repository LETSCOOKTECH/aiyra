pub mod state;

use std::fmt;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TransitionReason {
    DependencyFailure,
    ValidationFailure,
    SecurityViolation,
    ResourceExhaustion,
    SupervisorRestart,
    SnapshotRestore,
    UserShutdown,
    KernelShutdown,
    BootFailure,
    NormalExecution,
    Upgrade,
}

/// The Canonical Runtime Lifecycle States.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum LifecycleState {
    /// Initialized in memory but not yet processed by the platform.
    Created,
    /// Located by the Runtime Directory.
    Discovered,
    /// Verified by the Runtime Validation Engine.
    Validated,
    /// Recorded in the Runtime Registry.
    Registered,
    /// Bootstrapped by the Loader/Factory.
    Initialized,
    /// Waiting for Supervisor to schedule execution.
    Ready,
    /// Actively executing instructions.
    Running,
    /// Execution halted, but state remains in memory.
    Suspended,
    /// Restoring state from a crash or snapshot.
    Recovering,
    /// Graceful shutdown sequence initiated.
    Stopping,
    /// Completely halted.
    Stopped,
    /// Memory freed and removed from registry.
    Destroyed,
}

impl fmt::Display for LifecycleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self)
    }
}

impl LifecycleState {
    /// Validates if a transition from `self` to `next` is architecturally legal.
    pub fn can_transition_to(&self, next: &LifecycleState, _reason: Option<TransitionReason>) -> bool {
        match (self, next) {
            (LifecycleState::Created, LifecycleState::Discovered) => true,
            (LifecycleState::Discovered, LifecycleState::Validated) => true,
            (LifecycleState::Validated, LifecycleState::Registered) => true,
            (LifecycleState::Registered, LifecycleState::Initialized) => true,
            (LifecycleState::Initialized, LifecycleState::Ready) => true,
            (LifecycleState::Ready, LifecycleState::Running) => true,
            (LifecycleState::Running, LifecycleState::Suspended) => true,
            (LifecycleState::Running, LifecycleState::Stopping) => true,
            // A fault forces a transition to recovering
            (LifecycleState::Running, LifecycleState::Recovering) => true,
            (LifecycleState::Suspended, LifecycleState::Running) => true,
            (LifecycleState::Suspended, LifecycleState::Stopping) => true,
            (LifecycleState::Recovering, LifecycleState::Ready) => true,
            (LifecycleState::Recovering, LifecycleState::Stopped) => true,
            (LifecycleState::Stopping, LifecycleState::Stopped) => true,
            (LifecycleState::Stopped, LifecycleState::Destroyed) => true,
            // Invalid transitions
            _ => false,
        }
    }
}
