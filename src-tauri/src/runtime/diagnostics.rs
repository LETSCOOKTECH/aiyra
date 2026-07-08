use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::storage::{DiagnosticsStorage, DiagnosticsStorageImpl};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemMetrics {
    pub cpu_usage_percent: f32,
    pub ram_usage_mb: u64,
    pub open_handles: u32,
    pub thread_count: u32,
    pub db_latency_ms: u32,
    pub browser_latency_ms: Option<u32>,
    pub model_latency_ms: Option<u32>,
}

pub struct DiagnosticsService {
    storage: Arc<DiagnosticsStorageImpl>,
}

impl DiagnosticsService {
    pub fn new(storage: Arc<DiagnosticsStorageImpl>) -> Self {
        Self { storage }
    }

    pub async fn capture_snapshot(&self) -> Result<SystemMetrics, String> {
        // Here we would use sysinfo or OS hooks to capture real metrics
        let metrics = SystemMetrics {
            cpu_usage_percent: 5.0,
            ram_usage_mb: 256,
            open_handles: 42,
            thread_count: 12,
            db_latency_ms: 1,
            browser_latency_ms: None,
            model_latency_ms: None,
        };

        if let Ok(json) = serde_json::to_string(&metrics) {
            let _ = self.storage.log_snapshot(&json).await;
        }

        Ok(metrics)
    }
}

pub struct DiagnosticsRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for DiagnosticsRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.diagnostics")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for DiagnosticsRuntime {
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
        let storage = container
            .resolve::<DiagnosticsStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(DiagnosticsService::new(storage));

        container
            .register(ServiceScope::Singleton, "DiagnosticsService", service)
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
        RuntimeHealth::Healthy(std::collections::HashMap::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
