use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

#[derive(Debug, Clone)]
pub struct UniversalRuntimeMetadata {
    pub version: String,
    pub dependencies: Vec<RuntimeId>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RegistryError {
    DuplicateId(String),
    VersionConflict(String),
    MissingDependency(String),
}

pub struct RegistryService {
    // Dynamic UniversalRuntimes that can be loaded/unloaded
    registered_universal_runtimes: RwLock<HashMap<RuntimeId, UniversalRuntimeMetadata>>,
}

impl RegistryService {
    pub async fn is_registered(&self, id: &RuntimeId) -> bool {
        self.registered_universal_runtimes
            .read()
            .await
            .contains_key(id)
    }

    pub async fn register(
        &self,
        id: RuntimeId,
        metadata: UniversalRuntimeMetadata,
    ) -> Result<(), RegistryError> {
        let mut map = self.registered_universal_runtimes.write().await;

        if map.contains_key(&id) {
            return Err(RegistryError::DuplicateId(id.0.to_string()));
        }

        for dep in &metadata.dependencies {
            if !map.contains_key(dep) {
                return Err(RegistryError::MissingDependency(dep.0.to_string()));
            }
        }

        map.insert(id, metadata);
        Ok(())
    }
}

pub struct RegistryRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for RegistryRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.registry")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for RegistryRuntime {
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
        let service = Arc::new(RegistryService {
            registered_universal_runtimes: RwLock::new(HashMap::new()),
        });

        container
            .register(ServiceScope::Singleton, "RegistryService", service)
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
        let mut metrics = std::collections::HashMap::new();
        metrics.insert("status".to_string(), "active".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
