use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum ResourceType {
    CPU,
    RAM,
    GPU,
    DiskIO,
    Network,
    Threads,
    Processes,
    BrowserSessions,
    PTYSessions,
    DockerContainers,
    ModelTokens,
    SQLiteConnections,
    OpenFiles,
    TempStorage,
    Cache,
    Bandwidth,
    Energy,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceRequest {
    pub resource_type: ResourceType,
    pub amount: u64,
}

use tokio::sync::RwLock;

pub struct ResourceService {
    budgets: RwLock<std::collections::HashMap<ResourceType, u64>>,
    allocations:
        RwLock<std::collections::HashMap<String, std::collections::HashMap<ResourceType, u64>>>,
}

impl Default for ResourceService {
    fn default() -> Self {
        Self::new()
    }
}

impl ResourceService {
    pub fn new() -> Self {
        Self {
            budgets: RwLock::new(std::collections::HashMap::new()),
            allocations: RwLock::new(std::collections::HashMap::new()),
        }
    }

    pub async fn set_budget(&self, resource_type: ResourceType, limit: u64) {
        self.budgets.write().await.insert(resource_type, limit);
    }

    pub async fn request_resource(
        &self,
        execution_id: &str,
        request: ResourceRequest,
    ) -> Result<bool, String> {
        // Hold a single write lock for the entire read-then-allocate operation
        // to prevent TOCTOU races under concurrent allocation requests.
        let budgets = self.budgets.read().await;
        let limit = match budgets.get(&request.resource_type) {
            Some(&limit) => limit,
            None => {
                // Fail-closed: no budget configured = deny.
                // Callers must explicitly configure budgets via set_budget().
                return Err(format!(
                    "No budget configured for resource type {:?}. Call set_budget() first.",
                    request.resource_type
                ));
            }
        };
        drop(budgets); // Release read lock before taking write lock

        let mut allocations = self.allocations.write().await;

        // Recompute total allocated while holding the write lock to prevent races.
        let total_allocated: u64 = allocations
            .values()
            .filter_map(|exec_allocs| exec_allocs.get(&request.resource_type))
            .sum();

        if total_allocated + request.amount > limit {
            return Ok(false); // Budget exceeded
        }

        // Allocate atomically within the same write lock
        let exec_allocs = allocations.entry(execution_id.to_string()).or_default();
        *exec_allocs
            .entry(request.resource_type.clone())
            .or_insert(0) += request.amount;

        Ok(true)
    }

    pub async fn release_resource(
        &self,
        execution_id: &str,
        request: ResourceRequest,
    ) -> Result<(), String> {
        let mut allocations = self.allocations.write().await;
        if let Some(exec_allocs) = allocations.get_mut(execution_id) {
            if let Some(amount) = exec_allocs.get_mut(&request.resource_type) {
                *amount = amount.saturating_sub(request.amount);
            }
        }
        Ok(())
    }
}

pub struct ResourceRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ResourceRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.resource")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ResourceRuntime {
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
        let service = Arc::new(ResourceService::new());

        container
            .register(ServiceScope::Singleton, "ResourceService", service)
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
