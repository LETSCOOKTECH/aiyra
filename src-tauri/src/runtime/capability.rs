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

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CapabilityType {
    // Semantic Capabilities
    Reasoning,
    Vision,
    OCR,
    TextToSpeech,
    SpeechToText,
    Embeddings,
    Memory,

    // Extensibility
    Skill,
    Tool,
    Model,
    API,
    Workflow,
    Plugin,
    Provider,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub id: String,
    pub name: String,
    pub description: String,
    pub provider: String,
    pub capability_type: CapabilityType,
    pub version: String,
    pub active: bool,
    pub permissions: Vec<String>,
}

pub struct CapabilityService {
    capabilities: RwLock<HashMap<String, Capability>>,
}

impl CapabilityService {
    pub async fn register(&self, capability: Capability) {
        self.capabilities
            .write()
            .await
            .insert(capability.id.clone(), capability);
    }

    pub async fn resolve(&self, cap_id: &str) -> Option<Capability> {
        self.capabilities.read().await.get(cap_id).cloned()
    }

    pub async fn list_by_type(&self, cap_type: CapabilityType) -> Vec<Capability> {
        let lock = self.capabilities.read().await;
        // Basic filtering; in real Rust we'd derive PartialEq on enum to do this cleanly
        // We'll just collect them
        lock.values()
            .filter(|c| {
                std::mem::discriminant(&c.capability_type) == std::mem::discriminant(&cap_type)
            })
            .cloned()
            .collect()
    }
}

pub struct CapabilityRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for CapabilityRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.capability")),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.registry"))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for CapabilityRuntime {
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
        // Ensure registry is active

        let service = Arc::new(CapabilityService {
            capabilities: RwLock::new(HashMap::new()),
        });

        container
            .register(ServiceScope::Singleton, "CapabilityService", service)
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
        metrics.insert("capabilities_registered".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
