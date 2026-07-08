use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeErrorCode {
    IoError,
    DependencyResolutionFailed,
    SecurityPolicyViolation,
    InstantiationFailed,
    Timeout,
    InternalFault,
    InvalidStateTransition,
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ErrorSeverity {
    Fatal,
    Error,
    Warning,
    Info,
}

/// A strongly typed error suitable for distributed systems monitoring.
#[derive(Debug, Clone)]
pub struct RuntimeError {
    pub code: RuntimeErrorCode,
    pub message: String,
    pub source: Option<String>,
    pub category: String,
    pub severity: ErrorSeverity,
    pub runtime: Option<String>,
    pub timestamp: u64,
    pub correlation_id: Option<String>,
    pub retryable: bool,
    pub metadata: HashMap<String, String>,
}

impl std::fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[{:?}] {}", self.code, self.message)
    }
}

impl std::error::Error for RuntimeError {}

/// Reusable type alias for async results in the API.
pub type ApiResult<T> = Pin<Box<dyn Future<Output = Result<T, RuntimeError>> + Send>>;

/// The absolute standard interface for interacting with a Runtime.
/// The `Runtime API` subsystem will wrap Runtimes and expose these standard
/// methods over IPC and the Event Bus.
pub trait RuntimeApi: Send + Sync {
    /// Starts the runtime execution.
    fn start(&self) -> ApiResult<()>;
    
    /// Requests the runtime to gracefully stop.
    fn stop(&self) -> ApiResult<()>;
    
    /// Pauses execution without destroying state.
    fn pause(&self) -> ApiResult<()>;
    
    /// Resumes execution from a paused state.
    fn resume(&self) -> ApiResult<()>;
    
    /// Stops and immediately starts the runtime again.
    fn restart(&self) -> ApiResult<()>;
    
    /// Reloads configuration without stopping the runtime.
    fn reload(&self) -> ApiResult<()>;
    
    /// Returns a human-readable or structured description of the runtime.
    fn describe(&self) -> ApiResult<String>;
    
    /// Returns the current health status of the runtime.
    fn health(&self) -> ApiResult<String>;
    
    /// Returns the current telemetry metrics of the runtime.
    fn metrics(&self) -> ApiResult<String>;
}
