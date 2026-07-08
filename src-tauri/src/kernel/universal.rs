use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use std::any::Any;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub struct RuntimeId(pub std::borrow::Cow<'static, str>);

impl From<&str> for RuntimeId {
    fn from(s: &str) -> Self {
        RuntimeId(std::borrow::Cow::Owned(s.to_string()))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum RuntimeHealth {
    Healthy(std::collections::HashMap<String, String>),
    Degraded(String),
    Failed(String),
}

#[derive(Debug)]
pub enum RuntimeError {
    ConfigurationFailed(String),
    InitializationFailed(String),
    ValidationFailed(String),
    SelfTestFailed(String),
    StartFailed(String),
    PauseFailed(String),
    ResumeFailed(String),
    StopFailed(String),
    ShutdownFailed(String),
    RecoveryFailed(String),
    DependencyMissing(String),
    Timeout(String),
    CheckpointFailed(String),
    MigrateFailed(String),
    UpgradeFailed(String),
}

impl fmt::Display for RuntimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConfigurationFailed(msg) => write!(f, "Configuration Failed: {}", msg),
            Self::InitializationFailed(msg) => write!(f, "Initialization Failed: {}", msg),
            Self::ValidationFailed(msg) => write!(f, "Validation Failed: {}", msg),
            Self::SelfTestFailed(msg) => write!(f, "Self Test Failed: {}", msg),
            Self::StartFailed(msg) => write!(f, "Start Failed: {}", msg),
            Self::PauseFailed(msg) => write!(f, "Pause Failed: {}", msg),
            Self::ResumeFailed(msg) => write!(f, "Resume Failed: {}", msg),
            Self::StopFailed(msg) => write!(f, "Stop Failed: {}", msg),
            Self::ShutdownFailed(msg) => write!(f, "Shutdown Failed: {}", msg),
            Self::RecoveryFailed(msg) => write!(f, "Recovery Failed: {}", msg),
            Self::DependencyMissing(msg) => write!(f, "Dependency Missing: {}", msg),
            Self::Timeout(msg) => write!(f, "Timeout: {}", msg),
            Self::CheckpointFailed(msg) => write!(f, "Checkpoint Failed: {}", msg),
            Self::MigrateFailed(msg) => write!(f, "Migrate Failed: {}", msg),
            Self::UpgradeFailed(msg) => write!(f, "Upgrade Failed: {}", msg),
        }
    }
}

impl std::error::Error for RuntimeError {}

pub trait RuntimeFactory {
    type Config;
    fn new(config: Self::Config) -> Self;
}

#[derive(Debug, Clone, Default)]
pub struct EmptyConfig;

#[async_trait::async_trait]
pub trait UniversalRuntime: Send + Sync + Any {
    fn id(&self) -> RuntimeId;
    fn contract(&self) -> RuntimeContract;
    fn dependencies(&self) -> &'static [RuntimeId];

    // Standardized Lifecycle (Strict Boot Sequence)
    async fn configure(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError>;
    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError>;
    async fn health_check(&self) -> RuntimeHealth;

    // Runtime Lifecycle
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError>;
    async fn shutdown(&mut self) -> Result<(), RuntimeError>;
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    // State & Observability
    async fn checkpoint(&self) -> Result<String, RuntimeError> {
        Ok(String::new())
    }
    async fn metrics(&self) -> std::collections::HashMap<String, f64> {
        std::collections::HashMap::new()
    }
    async fn trace(&self) -> Vec<String> {
        Vec::new()
    }

    /// Returns the current lifecycle state of this runtime.
    /// Runtimes built on `RuntimeBase<T>` should return `base.state`.
    fn lifecycle_state(&self) -> crate::kernel::runtime_base::RuntimeLifecycleState {
        crate::kernel::runtime_base::RuntimeLifecycleState::Created
    }

    /// Returns a full production-grade metrics snapshot for this runtime.
    /// Runtimes built on `RuntimeBase<T>` should return `base.build_metrics()`.
    fn metrics_snapshot(&self) -> std::collections::HashMap<String, f64> {
        std::collections::HashMap::new()
    }

    // Lifecycle Evolution
    async fn migrate(&mut self, _target_version: &str) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn upgrade(&mut self, _new_binary: &[u8]) -> Result<(), RuntimeError> {
        Ok(())
    }

    fn as_any(&self) -> &dyn Any;
}
