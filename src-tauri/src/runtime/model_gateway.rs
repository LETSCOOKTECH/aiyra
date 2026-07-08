use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::RwLock;

use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::RuntimeBase;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelRequest {
    pub model_id: String,
    pub prompt: String,
    pub temperature: f32,
    pub max_tokens: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelResponse {
    pub text: String,
    pub usage: TokenUsage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}

#[async_trait]
pub trait ProviderAdapter: Send + Sync {
    fn provider_name(&self) -> &str;
    async fn execute(&self, req: &ModelRequest) -> Result<ModelResponse, String>;
}

pub struct ModelGatewayService {
    providers: RwLock<HashMap<String, Box<dyn ProviderAdapter>>>,
}

impl Default for ModelGatewayService {
    fn default() -> Self {
        Self::new()
    }
}

impl ModelGatewayService {
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
        }
    }

    pub async fn register_provider(&self, provider_name: &str, adapter: Box<dyn ProviderAdapter>) {
        let mut p = self.providers.write().await;
        p.insert(provider_name.to_string(), adapter);
    }

    pub async fn execute(
        &self,
        provider_name: &str,
        req: &ModelRequest,
    ) -> Result<ModelResponse, String> {
        let p = self.providers.read().await;
        if let Some(adapter) = p.get(provider_name) {
            adapter.execute(req).await
        } else {
            Err(format!("Provider {} not found", provider_name))
        }
    }
}

pub struct UniversalModelRuntime {
    base: RuntimeBase<ModelGatewayService>,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for UniversalModelRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.intelligence.model_gateway",
            ))),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for UniversalModelRuntime {
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }

    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        self.base.install(ModelGatewayService::new());
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Initialized)?;
        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::InitializationFailed("Not ready".into()));
        }
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Running)?;
        Ok(())
    }

    async fn pause(&mut self) -> Result<(), RuntimeError> {
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Paused)?;
        Ok(())
    }

    async fn resume(&mut self) -> Result<(), RuntimeError> {
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Running)?;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), RuntimeError> {
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Stopping)?;
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Stopped)?;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.base.uninstall();
        Ok(())
    }

    async fn recover(&mut self) -> Result<(), RuntimeError> {
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Recovering)?;
        self.base
            .transition(crate::kernel::runtime_base::RuntimeLifecycleState::Healthy)?;
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        self.base.build_health(std::collections::HashMap::new())
    }

    fn lifecycle_state(&self) -> crate::kernel::runtime_base::RuntimeLifecycleState {
        self.base.state
    }

    fn metrics_snapshot(&self) -> std::collections::HashMap<String, f64> {
        self.base.build_metrics()
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
