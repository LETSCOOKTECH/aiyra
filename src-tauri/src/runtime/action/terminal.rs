use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::context::ExecutionContext;
use crate::runtime::storage::ActionStorage;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalActionRequest {
    pub command: String,
    pub args: Vec<String>,
    pub cwd: Option<String>,
    pub env: Option<HashMap<String, String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalActionResponse {
    pub success: bool,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub error: Option<String>,
}

pub struct TerminalActionService {
    storage: Arc<dyn ActionStorage>,
}

impl TerminalActionService {
    pub fn new(storage: Arc<dyn ActionStorage>) -> Self {
        Self { storage }
    }

    pub async fn execute(
        &self,
        ctx: &ExecutionContext,
        req: TerminalActionRequest,
    ) -> Result<TerminalActionResponse, String> {
        // Prepare the command
        let mut cmd = tokio::process::Command::new(&req.command);
        cmd.args(&req.args);

        if let Some(cwd) = &req.cwd {
            cmd.current_dir(cwd);
        }

        if let Some(env) = &req.env {
            cmd.envs(env);
        }

        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());

        // Execute
        let mut success = false;
        let mut stdout = String::new();
        let mut stderr = String::new();
        let mut exit_code = None;
        let mut error = None;

        match cmd.output().await {
            Ok(output) => {
                success = output.status.success();
                exit_code = output.status.code();
                stdout = String::from_utf8_lossy(&output.stdout).to_string();
                stderr = String::from_utf8_lossy(&output.stderr).to_string();
            }
            Err(e) => {
                error = Some(e.to_string());
            }
        }

        let result_str = if success {
            "success".to_string()
        } else {
            error
                .clone()
                .unwrap_or_else(|| format!("exit_code: {:?}", exit_code))
        };

        // Log to storage (Audit)
        let _ = self
            .storage
            .log_action(
                &ctx.identity.execution_id,
                "terminal:execute",
                &req.command,
                &result_str,
            )
            .await;

        Ok(TerminalActionResponse {
            success,
            stdout,
            stderr,
            exit_code,
            error,
        })
    }
}

pub struct TerminalRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for TerminalRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.action.terminal")),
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
impl UniversalRuntime for TerminalRuntime {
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

        let service = Arc::new(TerminalActionService::new(provider.storage.clone()));

        container
            .register(ServiceScope::Singleton, "TerminalActionService", service)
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
        metrics.insert("commands_executed".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
