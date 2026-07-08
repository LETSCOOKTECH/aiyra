use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::context::ExecutionContext;
use crate::runtime::storage::ActionStorage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxActionRequest {
    pub container_image: Option<String>,
    pub command: String,
    pub env: Option<HashMap<String, String>>,
    pub timeout_ms: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxActionResponse {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

pub struct SandboxActionService {
    storage: Arc<dyn ActionStorage>,
}

impl SandboxActionService {
    pub fn new(storage: Arc<dyn ActionStorage>) -> Self {
        Self { storage }
    }

    pub async fn execute(
        &self,
        ctx: &ExecutionContext,
        req: SandboxActionRequest,
    ) -> Result<SandboxActionResponse, String> {
        // Skeleton for Sandbox interactions (e.g. Docker, WebAssembly runtime, Firecracker)
        // For now, we simulate success with a placeholder execution

        let success = true;
        let stdout = format!("Simulated sandbox execution of: {}", req.command);
        let stderr = String::new();
        let exit_code = Some(0);
        let error = None;

        let result_str = if success {
            "success".to_string()
        } else {
            "error".to_string()
        };

        // Log to storage (Audit)
        let _ = self
            .storage
            .log_action(
                &ctx.identity.execution_id,
                "sandbox:execute",
                &req.command,
                &result_str,
            )
            .await;

        Ok(SandboxActionResponse {
            success,
            stdout,
            stderr,
            exit_code,
            error,
        })
    }
}

pub struct SandboxRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for SandboxRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.action.sandbox")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.workspace")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.resource")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for SandboxRuntime {
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.id.0)
    }
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let provider = container
            .resolve::<crate::runtime::storage::ActionStorageProvider>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(SandboxActionService::new(provider.storage.clone()));

        container
            .register(ServiceScope::Singleton, "SandboxActionService", service)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;

        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        let mut metrics = HashMap::new();
        metrics.insert("sandbox_sessions".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
