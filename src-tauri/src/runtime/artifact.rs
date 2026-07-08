use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::any::Any;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::clock::ClockRuntime;
use crate::runtime::event_stream::{AiyraEvent, EventStream};
use crate::runtime::storage::{
    ArtifactStorage, ArtifactStorageImpl, WorkspaceStorage, WorkspaceStorageImpl,
};
use crate::runtime::types::*;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ArtifactCategory {
    Report,
    ExecutionGraph,
    Deliverable,
    IntermediateData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactMetadata {
    pub id: ArtifactId,
    pub workspace_id: WorkspaceId,
    pub execution_id: ExecutionId,
    pub original_filename: String,
    pub category: ArtifactCategory,
    pub mime_type: String,
    pub current_version: u32,
    pub history: Vec<ArtifactVersion>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactVersion {
    pub version: u32,
    pub size_bytes: u64,
    pub hash_sha256: String,
    pub created_at: DateTime<Utc>,
}

pub struct ArtifactService {
    storage: Arc<ArtifactStorageImpl>,
    workspace: Arc<WorkspaceStorageImpl>,
    event_stream: Arc<EventStream>,
}

impl ArtifactService {
    pub fn new(
        storage: Arc<ArtifactStorageImpl>,
        workspace: Arc<WorkspaceStorageImpl>,
        event_stream: Arc<EventStream>,
    ) -> Self {
        Self {
            storage,
            workspace,
            event_stream,
        }
    }

    pub async fn create_artifact(
        &self,
        workspace_id: WorkspaceId,
        execution_id: ExecutionId,
        filename: &str,
        category: ArtifactCategory,
        content: &[u8],
    ) -> Result<ArtifactMetadata, String> {
        let id = ArtifactId::new();
        let now = ClockRuntime::now();

        let mut hasher = Sha256::new();
        hasher.update(content);
        let hash_sha256: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();

        let size_bytes = content.len() as u64;

        let initial_version = ArtifactVersion {
            version: 1,
            size_bytes,
            hash_sha256: hash_sha256.clone(),
            created_at: now,
        };

        let metadata = ArtifactMetadata {
            id: id.clone(),
            workspace_id: workspace_id.clone(),
            execution_id,
            original_filename: filename.to_string(),
            category,
            mime_type: "application/octet-stream".to_string(),
            current_version: 1,
            history: vec![initial_version],
            created_at: now,
            updated_at: now,
        };

        // Get path and Write to storage
        let path = self
            .workspace
            .get_artifact_path(&workspace_id.0.to_string(), &id.0.to_string(), 1)
            .await?;
        self.storage.save_artifact(&path, content).await?;

        // Publish event
        self.event_stream.emit(AiyraEvent::ArtifactCreated {
            id: id.0.to_string(),
        });

        Ok(metadata)
    }

    pub async fn update_artifact(
        &self,
        mut metadata: ArtifactMetadata,
        content: &[u8],
    ) -> Result<ArtifactMetadata, String> {
        let new_version_num = metadata.current_version + 1;
        let now = ClockRuntime::now();

        let mut hasher = Sha256::new();
        hasher.update(content);
        let hash_sha256: String = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect();

        let size_bytes = content.len() as u64;

        let new_version = ArtifactVersion {
            version: new_version_num,
            size_bytes,
            hash_sha256: hash_sha256.clone(),
            created_at: now,
        };

        metadata.current_version = new_version_num;
        metadata.history.push(new_version);
        metadata.updated_at = now;

        // Get path and Write to storage
        let path = self
            .workspace
            .get_artifact_path(
                &metadata.workspace_id.0.to_string(),
                &metadata.id.0.to_string(),
                new_version_num,
            )
            .await?;
        self.storage.save_artifact(&path, content).await?;

        // Publish event
        self.event_stream.emit(AiyraEvent::ArtifactUpdated {
            id: metadata.id.0.to_string(),
        });

        Ok(metadata)
    }
}

pub struct ArtifactRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ArtifactRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.artifact")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ArtifactRuntime {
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
            .resolve::<ArtifactStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let workspace = container
            .resolve::<WorkspaceStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let event_stream = container
            .resolve::<EventStream>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(ArtifactService::new(storage, workspace, event_stream));

        container
            .register(ServiceScope::Singleton, "ArtifactService", service)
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
        metrics.insert("artifact_creation".to_string(), "operational".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
