use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::data_platform::DataPlatform;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use crate::runtime::config::ConfigurationService;
use crate::security::manifest::RuntimeManifest;
use crate::security::sandbox::ExecutionSandbox;
use crate::security::tokens::CapabilityToken;
use crate::security::vault::SecretVault;
use std::any::Any;
use std::borrow::Cow;

pub struct SecurityEngine {
    vault: SecretVault,
}

impl SecurityEngine {
    pub fn new(vault: SecretVault) -> Self {
        Self { vault }
    }

    pub fn vault(&self) -> &SecretVault {
        &self.vault
    }

    pub fn issue_token(
        &self,
        issuer: &str,
        subject: &str,
        capabilities: Vec<String>,
    ) -> CapabilityToken {
        CapabilityToken::new(issuer, subject, capabilities, Some(3600))
    }

    pub fn create_sandbox(&self, manifest: &RuntimeManifest) -> ExecutionSandbox {
        ExecutionSandbox::new(manifest.trust_level)
    }
}

pub struct SecurityRuntime {
    base: RuntimeBase<SecurityEngine>,
}

impl Default for SecurityRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl SecurityRuntime {
    pub fn new() -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(Cow::Borrowed("aiyra.platform.security"))),
        }
    }

    pub fn engine(&self) -> Result<&SecurityEngine, RuntimeError> {
        self.base.engine()
    }
}

#[async_trait::async_trait]
impl UniversalRuntime for SecurityRuntime {
    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }

    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        &[
            RuntimeId(Cow::Borrowed("aiyra.core.configuration")),
            RuntimeId(Cow::Borrowed("aiyra.core.storage")),
        ]
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let config_service = container
            .resolve::<ConfigurationService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let data_platform = container
            .resolve::<DataPlatform>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let secret_handle = data_platform.secret_handle();
        secret_handle.initialize().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("Failed to initialize secrets table: {}", e))
        })?;

        let config_dir = &config_service.paths().config_dir;
        let master_key = SecretVault::resolve_master_key(config_dir).map_err(|e| {
            RuntimeError::InitializationFailed(format!("Failed to resolve master key: {}", e))
        })?;

        let vault = SecretVault::new(secret_handle, master_key);
        let engine = SecurityEngine::new(vault);

        self.base.install(engine);
        self.base.transition(RuntimeLifecycleState::Validated)?;
        self.base.transition(RuntimeLifecycleState::Initialized)
    }

    async fn self_test(&self) -> Result<(), RuntimeError> {
        let engine = self.base.engine()?;
        let token = engine.issue_token("system", "test", vec!["test.cap".into()]);
        if !token.is_valid() || !token.has_capability("test.cap") {
            return Err(RuntimeError::SelfTestFailed(
                "Security token test failed".into(),
            ));
        }
        Ok(())
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::StartFailed("Not initialized".into()));
        }
        self.base.transition(RuntimeLifecycleState::Running)
    }

    async fn pause(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Paused)
    }

    async fn resume(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Running)
    }

    async fn stop(&mut self) -> Result<(), RuntimeError> {
        let _ = self.base.transition(RuntimeLifecycleState::Stopping);
        self.base.transition(RuntimeLifecycleState::Stopped)
    }

    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.base.uninstall();
        Ok(())
    }

    async fn recover(&mut self) -> Result<(), RuntimeError> {
        let _ = self.base.transition(RuntimeLifecycleState::Recovering);
        self.base.transition(RuntimeLifecycleState::Healthy)
    }

    async fn health_check(&self) -> RuntimeHealth {
        self.base.build_health(std::collections::HashMap::new())
    }

    fn lifecycle_state(&self) -> RuntimeLifecycleState {
        self.base.state
    }

    fn metrics_snapshot(&self) -> std::collections::HashMap<String, f64> {
        self.base.build_metrics()
    }

    fn as_any(&self) -> &dyn Any {
        self.base.as_any_ref()
    }
}
