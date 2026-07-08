use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::context::ExecutionContext;
use crate::runtime::execution::ExecutionService;

pub struct ExecutorService {
    execution_service: Arc<ExecutionService>,
}

impl ExecutorService {
    pub fn new(execution_service: Arc<ExecutionService>) -> Self {
        Self { execution_service }
    }

    pub async fn execute_node(
        &self,
        graph_id: &str,
        node_id: &str,
        _ctx: &ExecutionContext,
    ) -> Result<(), String> {
        // Assume node state is already Reserved/Running via Orchestrator

        // Dispatch to Action Layer happens here

        let _ = self
            .execution_service
            .transition_node_state(
                graph_id,
                node_id,
                crate::runtime::execution::NodeState::Verifying,
            )
            .await;
        let _ = self
            .execution_service
            .transition_node_state(
                graph_id,
                node_id,
                crate::runtime::execution::NodeState::Completed,
            )
            .await;

        // Resolve dependencies now that this node is completed
        let _ = self.execution_service.resolve_dependencies(graph_id).await;

        Ok(())
    }
}

pub struct ExecutorRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ExecutorRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.intelligence.executor",
            )),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.execution",
            ))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ExecutorRuntime {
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
        let execution_service = container
            .resolve::<ExecutionService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(ExecutorService::new(execution_service));

        container
            .register(ServiceScope::Singleton, "ExecutorService", service)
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
