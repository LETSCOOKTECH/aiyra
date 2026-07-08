use crate::intelligence::research::views::PlanningView;
use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::context::ExecutionContext;
use crate::runtime::execution::{ExecutionGraph, ExecutionNode, NodeState};
use crate::runtime::goal::CanonicalGoal;
use crate::runtime::model_gateway::ModelGatewayService;
use async_trait::async_trait;
use std::sync::Arc;

pub struct PlannerService {
    _model_gateway: Arc<ModelGatewayService>,
}

impl PlannerService {
    pub fn new(model_gateway: Arc<ModelGatewayService>) -> Self {
        Self {
            _model_gateway: model_gateway,
        }
    }

    pub async fn plan(
        &self,
        goal: &CanonicalGoal,
        _view: &PlanningView,
        _ctx: &ExecutionContext,
    ) -> Result<ExecutionGraph, String> {
        // Stub: In reality, we query the ModelGatewayService to decompose the goal, using the PlanningView to inform the constraints.
        // For now, we just construct an empty graph.
        let graph = ExecutionGraph::new(format!("graph_for_{}", goal.id));

        // Mock generation of a single node
        let _node = ExecutionNode {
            id: "node_1".to_string(),
            action_type: "terminal".to_string(),
            payload: "{}".to_string(),
            dependencies: vec![],
            retry_strategy: None,
            state: NodeState::Pending,
            result: None,
            attempts_consumed: 0,
        };
        // We could insert the node into the graph if ExecutionGraph exposed an add_node method.
        // This will be expanded when LLM integration happens.

        Ok(graph)
    }
}

pub struct PlannerRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for PlannerRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.intelligence.planner",
            )),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.intelligence.model_gateway",
            ))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for PlannerRuntime {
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

        let service = Arc::new(PlannerService::new(model_gateway));

        container
            .register(ServiceScope::Singleton, "PlannerService", service)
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

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}
