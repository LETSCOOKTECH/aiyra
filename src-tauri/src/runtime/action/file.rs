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
pub struct FileActionRequest {
    pub operation: String,
    pub path: String,
    pub content: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileActionResponse {
    pub success: bool,
    pub data: Option<String>,
    pub error: Option<String>,
}

pub struct FileActionService {
    storage: Arc<dyn ActionStorage>,
}

impl FileActionService {
    pub fn new(storage: Arc<dyn ActionStorage>) -> Self {
        Self { storage }
    }

    pub async fn execute(
        &self,
        ctx: &ExecutionContext,
        req: FileActionRequest,
    ) -> Result<FileActionResponse, String> {
        let path = std::path::Path::new(&req.path);

        // Basic path traversal protection - in reality this would check against Workspace bounds
        if req.path.contains("..") {
            return Err("Path traversal detected".into());
        }

        let mut data = None;
        let mut error = None;
        let success = match req.operation.as_str() {
            "read" => match std::fs::read_to_string(path) {
                Ok(content) => {
                    data = Some(content);
                    true
                }
                Err(e) => {
                    error = Some(e.to_string());
                    false
                }
            },
            "write" => {
                if let Some(content) = &req.content {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(path, content) {
                        Ok(_) => true,
                        Err(e) => {
                            error = Some(e.to_string());
                            false
                        }
                    }
                } else {
                    error = Some("Write operation requires content".into());
                    false
                }
            }
            "delete" => match std::fs::remove_file(path) {
                Ok(_) => true,
                Err(e) => {
                    error = Some(e.to_string());
                    false
                }
            },
            _ => {
                error = Some(format!("Unknown operation: {}", req.operation));
                false
            }
        };

        let result = if success {
            "success".to_string()
        } else {
            error.clone().unwrap_or_else(|| "unknown error".into())
        };

        // Log to storage (Audit)
        let _ = self
            .storage
            .log_action(
                &ctx.identity.execution_id,
                &format!("file:{}", req.operation),
                &req.path,
                &result,
            )
            .await;

        Ok(FileActionResponse {
            success,
            data,
            error,
        })
    }
}

pub struct FileRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for FileRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.action.file")),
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
impl UniversalRuntime for FileRuntime {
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

        let service = Arc::new(FileActionService::new(provider.storage.clone()));

        container
            .register(ServiceScope::Singleton, "FileActionService", service)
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
        metrics.insert("files_processed".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
