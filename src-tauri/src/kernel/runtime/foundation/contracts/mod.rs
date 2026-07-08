use crate::kernel::runtime::foundation::metadata::SemanticVersion;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OwnerType {
    System,
    User,
    Plugin,
    Runtime,
    Kernel,
    Remote,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IsolationLevel {
    Thread,
    Process,
    Container,
    VM,
    WASM,
    Local,
    Remote,
    Hybrid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthState {
    Unknown,
    Healthy,
    Warning,
    Degraded,
    Recovering,
    Faulted,
    Offline,
}

/// Represents ownership rules for a runtime instance.
pub trait OwnershipContract: Send + Sync {
    /// Returns the typed identity of the owner that instantiated this runtime.
    fn owner_type(&self) -> OwnerType;
    /// Determines if the provided identity can assume ownership.
    fn can_transfer_ownership(&self, new_owner: &str) -> bool;
}

/// Represents memory and execution isolation boundaries.
pub trait IsolationContract: Send + Sync {
    /// Returns true if this runtime is operating in a strict sandbox.
    fn is_sandboxed(&self) -> bool;
    /// Returns the typed isolation tier.
    fn isolation_tier(&self) -> IsolationLevel;
}

/// Represents strict resource quotas (CPU, RAM, Disk, Network).
pub trait ResourceLimitsContract: Send + Sync {
    fn max_memory_bytes(&self) -> u64;
    fn max_cpu_threads(&self) -> u32;
    fn can_allocate(&self, memory_bytes: u64) -> bool;
}

/// Represents the health reporting capabilities of the runtime.
pub trait HealthContract: Send + Sync {
    /// Returns the structured health state.
    fn health_state(&self) -> HealthState;
    /// Provides a diagnostic string of current internal state.
    fn diagnostics(&self) -> String;
}

/// Represents the observability integration of the runtime.
pub trait ObservabilityContract: Send + Sync {
    /// Returns the trace context for correlating logs and events.
    fn trace_id(&self) -> String;
}

/// Represents the capability-based security perimeter.
pub trait SecurityContract: Send + Sync {
    /// Evaluates if the runtime possesses a specific capability token.
    fn has_capability(&self, capability_uri: &str) -> bool;
}

/// Represents the upgradeability constraints of the runtime.
pub trait UpgradeContract: Send + Sync {
    /// Returns true if this runtime supports hot-reloading state to a new version.
    fn supports_hot_reload(&self) -> bool;
    /// The current semantic version of the runtime code.
    fn version(&self) -> SemanticVersion;
}

/// Represents state persistence guarantees.
pub trait PersistenceContract: Send + Sync {
    /// Returns true if the runtime state can be serialized to disk.
    fn is_durable(&self) -> bool;
}

/// Represents the graceful shutdown mechanisms.
pub trait ShutdownContract: Send + Sync {
    /// Requests a graceful shutdown. Returns true if acknowledged.
    fn request_graceful_shutdown(&self) -> bool;
    /// Returns the maximum time (in milliseconds) the supervisor should wait before sending SIGKILL.
    fn timeout_ms(&self) -> u64;
}

/// The overarching Canonical Runtime Contract.
/// Every runtime in AIYRA must implement this.
pub trait CanonicalRuntimeContract:
    OwnershipContract
    + IsolationContract
    + ResourceLimitsContract
    + HealthContract
    + ObservabilityContract
    + SecurityContract
    + UpgradeContract
    + PersistenceContract
    + ShutdownContract
{
    /// Unique identifier for this runtime instance.
    fn instance_id(&self) -> String;
}
