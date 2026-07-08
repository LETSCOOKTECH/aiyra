use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::{DependencyLevel, RuntimeContract, RuntimeDependency};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

/// Core metrics for the Economics Engine
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BudgetMetrics {
    pub total_tokens_used: u64,
    pub total_gpu_ms: u64,
    pub total_wall_clock_ms: u64,
    pub total_cost_cents: u64,
    pub projected_roi: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomicsDecision {
    pub allowed: bool,
    pub reason: String,
    pub projected_cost_cents: u64,
}

pub struct EconomicsService {
    metrics: Arc<RwLock<BudgetMetrics>>,
}

impl Default for EconomicsService {
    fn default() -> Self {
        Self::new()
    }
}

impl EconomicsService {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(BudgetMetrics::default())),
        }
    }

    pub async fn evaluate_cost(
        &self,
        projected_tokens: u64,
        projected_gpu_ms: u64,
    ) -> EconomicsDecision {
        let metrics = self.metrics.read().await;

        let max_tokens = 1_000_000;
        let max_gpu_ms = 3_600_000;

        if metrics.total_tokens_used + projected_tokens > max_tokens {
            return EconomicsDecision {
                allowed: false,
                reason: format!(
                    "Exceeds token budget (limit: {}, current: {}, projected: {})",
                    max_tokens, metrics.total_tokens_used, projected_tokens
                ),
                projected_cost_cents: 0,
            };
        }

        if metrics.total_gpu_ms + projected_gpu_ms > max_gpu_ms {
            return EconomicsDecision {
                allowed: false,
                reason: format!(
                    "Exceeds GPU budget (limit: {}ms, current: {}ms, projected: {}ms)",
                    max_gpu_ms, metrics.total_gpu_ms, projected_gpu_ms
                ),
                projected_cost_cents: 0,
            };
        }

        let projected_cost_cents = projected_tokens / 10_000;

        EconomicsDecision {
            allowed: true,
            reason: "Within budget constraints".to_string(),
            projected_cost_cents,
        }
    }

    pub async fn record_usage(
        &self,
        tokens: u64,
        gpu_ms: u64,
        wall_clock_ms: u64,
        cost_cents: u64,
    ) {
        let mut metrics = self.metrics.write().await;
        metrics.total_tokens_used += tokens;
        metrics.total_gpu_ms += gpu_ms;
        metrics.total_wall_clock_ms += wall_clock_ms;
        metrics.total_cost_cents += cost_cents;
    }
}

pub struct EconomicsRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for EconomicsRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.economics")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for EconomicsRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("EconomicsService".to_string());
        contract.dependencies.push(RuntimeDependency {
            id: "ResourceService".to_string(),
            level: DependencyLevel::Required,
            version_req: "*".to_string(),
        });
        contract
    }

    fn id(&self) -> RuntimeId {
        self.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let service = Arc::new(EconomicsService::new());
        container
            .register(ServiceScope::Singleton, "EconomicsService", service)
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
