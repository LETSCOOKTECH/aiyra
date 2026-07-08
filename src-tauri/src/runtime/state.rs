use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::storage::{StateStorage, StateStorageImpl};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StateType {
    ExecutionState,
    WorkspaceState,
    UIState,
    ToolState,
    BrowserState,
    ModelState,
    RecoveryState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatePayload {
    pub state_type: StateType,
    pub payload_json: String,
}

pub struct StateService {
    storage: Arc<StateStorageImpl>,
}

impl StateService {
    pub fn new(storage: Arc<StateStorageImpl>) -> Self {
        Self { storage }
    }

    pub async fn snapshot_state(&self, key: &str, state: StatePayload) -> Result<(), String> {
        if let Ok(json) = serde_json::to_string(&state) {
            self.storage.persist_state(key, &json).await
        } else {
            Err("Failed to serialize state".to_string())
        }
    }

    pub async fn recover_state(&self, key: &str) -> Result<Option<StatePayload>, String> {
        let json_opt = self.storage.retrieve_state(key).await?;
        if let Some(json) = json_opt {
            let state = serde_json::from_str(&json)
                .map_err(|e| format!("Failed to deserialize: {:?}", e))?;
            Ok(Some(state))
        } else {
            Ok(None)
        }
    }
}

pub struct StateRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for StateRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.state")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for StateRuntime {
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
            .resolve::<StateStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(StateService::new(storage));

        container
            .register(ServiceScope::Singleton, "StateService", service)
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
