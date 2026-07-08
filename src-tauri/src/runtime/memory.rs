use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::data_platform::DataPlatform;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::types::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub workspace_id: WorkspaceId,
    pub key: String,
    pub value: String,
    pub created_at: DateTime<Utc>,
    pub metadata: HashMap<String, String>,
}

pub struct MemoryService {
    handle: crate::kernel::data_platform::MemoryDataHandle,
}

impl MemoryService {
    pub fn new(handle: crate::kernel::data_platform::MemoryDataHandle) -> Self {
        Self { handle }
    }

    pub async fn store_context(
        &self,
        workspace_id: WorkspaceId,
        key: &str,
        value: &str,
    ) -> Result<(), String> {
        let entry = MemoryEntry {
            workspace_id: workspace_id.clone(),
            key: key.to_string(),
            value: value.to_string(),
            created_at: crate::runtime::clock::ClockRuntime::now(),
            metadata: HashMap::new(),
        };

        // Serialize and persist via Storage Runtime boundary
        let serialized = serde_json::to_string(&entry).map_err(|e| e.to_string())?;

        let storage_key = format!("{}_{}", workspace_id.0, key);
        self.handle.store_memory(&storage_key, &serialized).await?;

        // Note: Future versions will emit `ContextStored` events to EventStream
        Ok(())
    }

    pub async fn retrieve_context(
        &self,
        workspace_id: WorkspaceId,
        query: &str,
    ) -> Result<Vec<MemoryEntry>, String> {
        // Query the underlying storage engine for matches
        let results = self.handle.retrieve_memory(query).await?;

        let mut entries = Vec::new();
        for res in results {
            if let Ok(entry) = serde_json::from_str::<MemoryEntry>(&res) {
                if entry.workspace_id == workspace_id {
                    entries.push(entry);
                }
            }
        }

        Ok(entries)
    }

    pub async fn consolidate_session(&self, _session_id: &str) -> Result<(), String> {
        // In a real system, this would compress old context arrays, summarize long chats, etc.
        Ok(())
    }
}

pub struct MemoryRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for MemoryRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.memory")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for MemoryRuntime {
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
        let data_platform = container
            .resolve::<DataPlatform>(ServiceScope::Singleton)
            .await
            .map_err(|e| {
                RuntimeError::DependencyMissing(format!("DataPlatform missing: {:?}", e))
            })?;

        let handle = data_platform.memory_handle();
        handle.initialize().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("MemoryDataHandle init failed: {}", e))
        })?;

        let service = Arc::new(MemoryService::new(handle));

        container
            .register(ServiceScope::Singleton, "MemoryService", service)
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
        metrics.insert("context_storage".to_string(), "operational".to_string());
        metrics.insert("vector_search".to_string(), "disabled".to_string()); // Not implemented yet
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
