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
pub struct BrowserActionRequest {
    pub action: String,
    pub url: Option<String>,
    pub selector: Option<String>,
    pub text: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserActionResponse {
    pub success: bool,
    pub content: Option<String>,
    pub error: Option<String>,
}

pub struct BrowserActionService {
    storage: Arc<dyn ActionStorage>,
}

impl BrowserActionService {
    pub fn new(storage: Arc<dyn ActionStorage>) -> Self {
        Self { storage }
    }

    pub async fn execute(
        &self,
        ctx: &ExecutionContext,
        req: BrowserActionRequest,
    ) -> Result<BrowserActionResponse, String> {
        // Skeleton for Browser interactions
        let mut success = false;
        let mut content = None;
        let mut error = None;

        match req.action.as_str() {
            "navigate" => {
                if let Some(url) = &req.url {
                    // Simulate fetching the page
                    success = true;
                    content = Some(format!("Simulated page content of {}", url));
                } else {
                    error = Some("navigate requires 'url'".into());
                }
            }
            "click" => {
                if let Some(selector) = &req.selector {
                    success = true;
                    content = Some(format!("Clicked on {}", selector));
                } else {
                    error = Some("click requires 'selector'".into());
                }
            }
            "type" => {
                if req.selector.is_some() && req.text.is_some() {
                    success = true;
                    content = Some("Typed text".into());
                } else {
                    error = Some("type requires 'selector' and 'text'".into());
                }
            }
            _ => {
                error = Some(format!("Unknown browser action: {}", req.action));
            }
        }

        let result_str = if success {
            "success".to_string()
        } else {
            error.clone().unwrap_or_else(|| "unknown error".into())
        };

        // Log to storage (Audit)
        let _ = self
            .storage
            .log_action(
                &ctx.identity.execution_id,
                &format!("browser:{}", req.action),
                req.url.as_deref().unwrap_or(""),
                &result_str,
            )
            .await;

        Ok(BrowserActionResponse {
            success,
            content,
            error,
        })
    }
}

pub struct BrowserRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for BrowserRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.action.browser")),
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
impl UniversalRuntime for BrowserRuntime {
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

        let service = Arc::new(BrowserActionService::new(provider.storage.clone()));

        container
            .register(ServiceScope::Singleton, "BrowserActionService", service)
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
        metrics.insert("browser_sessions".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
