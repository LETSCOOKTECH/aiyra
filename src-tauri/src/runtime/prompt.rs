use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::execution::ContextSnapshot;
use crate::runtime::goal::CanonicalGoal;
use crate::runtime::model_gateway::ModelGatewayService;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextFrame {
    pub prompt: String,
    pub references: Vec<String>,
}

pub struct PromptService {
    _model_gateway: Arc<ModelGatewayService>,
}

impl PromptService {
    pub fn new(model_gateway: Arc<ModelGatewayService>) -> Self {
        Self {
            _model_gateway: model_gateway,
        }
    }

    pub async fn compile_context(
        &self,
        goal: &CanonicalGoal,
        _state: &ContextSnapshot,
        _history: &[String],
    ) -> Result<ContextFrame, String> {
        // Semantic context compilation
        // In reality, this pulls from Policy for constraints, Workspace for limits, etc.
        let frame = ContextFrame {
            prompt: format!("System Instruction: You are an autonomous agent kernel.\nActive Goal: {}\nConstraints: {:?}", goal.objective, goal.constraints),
            references: vec!["terminal".into(), "file_write".into(), "file_read".into()],
        };
        Ok(frame)
    }
}

pub struct PromptRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for PromptRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.intelligence.prompt")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for PromptRuntime {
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
        let model_gateway = container
            .resolve::<ModelGatewayService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;
        let service = Arc::new(PromptService::new(model_gateway));

        container
            .register(ServiceScope::Singleton, "PromptService", service)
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
