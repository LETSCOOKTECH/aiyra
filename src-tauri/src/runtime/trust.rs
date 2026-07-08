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

/// Core metrics for the Trust Engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustMetrics {
    pub average_confidence: f64,
    pub total_verified_claims: u64,
    pub total_hallucination_suspicions: u64,
    pub risk_score: f64, // 0.0 to 100.0 (higher is riskier)
}

impl Default for TrustMetrics {
    fn default() -> Self {
        Self {
            average_confidence: 1.0, // Start with full confidence
            total_verified_claims: 0,
            total_hallucination_suspicions: 0,
            risk_score: 0.0,
        }
    }
}

pub struct TrustService {
    metrics: Arc<RwLock<TrustMetrics>>,
}

impl Default for TrustService {
    fn default() -> Self {
        Self::new()
    }
}

impl TrustService {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(TrustMetrics::default())),
        }
    }

    pub async fn report_interaction(
        &self,
        confidence: f64,
        is_verified: bool,
        is_suspicious: bool,
    ) {
        let mut metrics = self.metrics.write().await;

        metrics.average_confidence = (metrics.average_confidence * 0.9) + (confidence * 0.1);

        if is_verified {
            metrics.total_verified_claims += 1;
            metrics.risk_score = f64::max(0.0, metrics.risk_score - 1.0);
        }

        if is_suspicious {
            metrics.total_hallucination_suspicions += 1;
            metrics.risk_score = f64::min(100.0, metrics.risk_score + 5.0);
        }
    }

    pub async fn evaluate_risk(&self, operation_risk_factor: f64) -> bool {
        let metrics = self.metrics.read().await;
        let threshold = 100.0 - metrics.risk_score;
        operation_risk_factor < threshold
    }
}

pub struct TrustRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for TrustRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.trust")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for TrustRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("TrustService".to_string());
        contract.dependencies.push(RuntimeDependency {
            id: "VerifierService".to_string(),
            level: DependencyLevel::Optional,
            version_req: "*".to_string(),
        });
        contract.dependencies.push(RuntimeDependency {
            id: "DiagnosticsService".to_string(),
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
        let service = Arc::new(TrustService::new());
        container
            .register(ServiceScope::Singleton, "TrustService", service)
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
