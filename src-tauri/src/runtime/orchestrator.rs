use crate::runtime::event_stream::{AiyraEvent, EventStream};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuntimeState {
    Initializing,
    HealthCheck,
    Ready,
    Idle,
    WorkspaceLoaded,
    Planning,
    Executing,
    Waiting,
    Paused,
    Recovering,
    Completed,
    Shutdown,
}

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::runtime::execution::ContextSnapshot;
use crate::runtime::execution::ExecutionService;
use crate::runtime::executor::ExecutorService;
use crate::runtime::goal::GoalService;
use crate::runtime::planner::PlannerService;
use crate::runtime::prompt::PromptService;

#[derive(Clone)]
pub struct RuntimeOrchestrator {
    state: Arc<RwLock<RuntimeState>>,
    event_stream: EventStream,
    container: Arc<ServiceContainer>,
}

impl RuntimeOrchestrator {
    pub fn new(event_stream: EventStream, container: Arc<ServiceContainer>) -> Self {
        Self {
            state: Arc::new(RwLock::new(RuntimeState::Initializing)),
            event_stream,
            container,
        }
    }

    pub async fn get_state(&self) -> RuntimeState {
        let state = self.state.read().await;
        state.clone()
    }

    pub async fn transition_to(&self, new_state: RuntimeState) {
        let mut state = self.state.write().await;
        *state = new_state.clone();
        self.event_stream
            .emit(AiyraEvent::StateTransitioned { state: new_state });
    }

    pub async fn start_execution_loop(&self) {
        let exec_svc = self
            .container
            .resolve::<ExecutionService>(ServiceScope::Singleton)
            .await
            .unwrap();
        let executor_svc = self
            .container
            .resolve::<ExecutorService>(ServiceScope::Singleton)
            .await
            .unwrap();
        let state = self.state.clone();

        tokio::spawn(async move {
            loop {
                // If orchestrator is paused or shutdown, handle it
                let current_state = state.read().await.clone();
                if current_state == RuntimeState::Shutdown {
                    break;
                }

                if let Some((_priority, graph_id, node_id)) = exec_svc.dequeue_node().await {
                    let _ = exec_svc
                        .transition_node_state(
                            &graph_id,
                            &node_id,
                            crate::runtime::execution::NodeState::Reserved,
                        )
                        .await;
                    let _ = exec_svc
                        .transition_node_state(
                            &graph_id,
                            &node_id,
                            crate::runtime::execution::NodeState::Running,
                        )
                        .await;

                    let ctx = crate::runtime::context::ExecutionContext::new("sys", "ws");
                    let _ = executor_svc.execute_node(&graph_id, &node_id, &ctx).await;
                } else {
                    tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                }
            }
        });
    }

    pub async fn submit_intent(&self, intent: &str) -> Result<(), String> {
        self.transition_to(RuntimeState::Planning).await;

        let goal_svc = self
            .container
            .resolve::<GoalService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;
        let planner_svc = self
            .container
            .resolve::<PlannerService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;
        let prompt_svc = self
            .container
            .resolve::<PromptService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;
        let exec_svc = self
            .container
            .resolve::<ExecutionService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;
        let _executor_svc = self
            .container
            .resolve::<ExecutorService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;

        let query_svc = self
            .container
            .resolve::<crate::runtime::object::query::QueryService>(ServiceScope::Singleton)
            .await
            .map_err(|e| format!("{:?}", e))?;
        let projection_rt =
            crate::intelligence::research::projection::ProjectionRuntime::new(query_svc);

        // 1. Goal
        let goal_ctx = goal_svc.compile_goal(intent).await?;

        // 2. Plan (ExecutionGraph)
        let initial_exec_ctx = crate::runtime::context::ExecutionContext::new("sys", "ws");
        let view = projection_rt
            .build_planning_projection()
            .await
            .map_err(|e| format!("Failed to build planning projection: {}", e))?;
        let graph = planner_svc
            .plan(&goal_ctx, &view, &initial_exec_ctx)
            .await?;

        // Register graph
        exec_svc.register_graph(graph.clone()).await?;

        // 3. Compile Context
        let state_snapshot = ContextSnapshot {
            execution_id: graph.id.clone(),
            timestamp: 0,
            workspace: crate::runtime::workspace::WorkspaceManifest::default(),
            config: crate::runtime::config::Configuration::default(),
            policies: vec![],
            budget_state: "".to_string(),
            scheduler_state: "".to_string(),
            trace_id: "".to_string(),
            artifact_refs: vec![],
            memory_refs: vec![],
        };
        let history = vec![];
        let _context_frame = prompt_svc
            .compile_context(&goal_ctx, &state_snapshot, &history)
            .await?;

        // 4. Execute (Trigger dependency resolution to enqueue root nodes)
        self.transition_to(RuntimeState::Executing).await;
        exec_svc.resolve_dependencies(&graph.id).await?;

        // The background execution loop will pick up Ready nodes from the queue
        // We do not transition to Completed synchronously anymore.

        Ok(())
    }
}
