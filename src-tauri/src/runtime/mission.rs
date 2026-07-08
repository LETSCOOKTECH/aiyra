use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::clock::ClockRuntime;
use crate::runtime::types::MissionId;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MissionStatus {
    Draft,
    Active,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Mission {
    pub id: MissionId,
    pub title: String,
    pub description: String,
    pub status: MissionStatus,
    pub goals: Vec<String>, // IDs of associated goals
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

pub struct MissionManager {
    missions: Arc<RwLock<HashMap<String, Mission>>>,
}

impl Default for MissionManager {
    fn default() -> Self {
        Self::new()
    }
}

impl MissionManager {
    pub fn new() -> Self {
        Self {
            missions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_mission(&self, title: &str, description: &str) -> Mission {
        let id = MissionId::new();
        let now = ClockRuntime::now();
        let mission = Mission {
            id: id.clone(),
            title: title.to_string(),
            description: description.to_string(),
            status: MissionStatus::Draft,
            goals: Vec::new(),
            created_at: now,
            updated_at: now,
            completed_at: None,
        };

        let mut lock = self.missions.write().await;
        lock.insert(id.0.to_string(), mission.clone());
        mission
    }

    pub async fn get_mission(&self, id: &str) -> Option<Mission> {
        let lock = self.missions.read().await;
        lock.get(id).cloned()
    }
}

pub struct MissionRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for MissionRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.mission")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for MissionRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("MissionManager".to_string());
        contract
    }

    fn id(&self) -> RuntimeId {
        self.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let manager = Arc::new(MissionManager::new());
        container
            .register(ServiceScope::Singleton, "MissionManager", manager)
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
        RuntimeHealth::Healthy(HashMap::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
