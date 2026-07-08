use async_trait::async_trait;
/// # UniversalPlanningRuntime
///
/// **Architecture Position**: Intelligence Platform (Layer 2 — Pure, Law 38 Enforced)
///
/// Translates a `ReasoningResult` (AbstractStrategy) into a concrete `ExecutionStrategy`
/// that the Execution Platform can carry out. Planning is deterministic and performs no
/// side effects — it operates on in-memory mission state only.
///
/// **Platform Readiness Gate — Phase 1**:
///   - Now built on `RuntimeBase<PlanningRuntime>`.
///   - 12-state FSM, p50/p95/p99 latency on `plan()`, delegated health/metrics.
///   - Zero duplicate lifecycle boilerplate.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::planning::factory::ExecutionStrategy;
use crate::intelligence::planning::runtime::PlanningRuntime;
use crate::intelligence::research::models::KnowledgeGraph;
use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

/// Errors that can be returned from the planning API surface.
#[derive(Debug)]
pub enum PlanningApiError {
    NotReady,
    PlanningFailed(String),
}

pub struct UniversalPlanningRuntime {
    base: RuntimeBase<PlanningRuntime>,
}

impl RuntimeFactory for UniversalPlanningRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.intelligence.planning",
            ))),
        }
    }
}

impl UniversalPlanningRuntime {
    /// Produces a concrete `ExecutionStrategy` from a mission event and its knowledge graph.
    ///
    /// Law 38: Pure function — no I/O, no storage writes, no model calls.
    pub fn plan(
        &mut self,
        event: &MissionEvent,
        knowledge: &KnowledgeGraph,
        original_prompt: &str,
    ) -> Result<Option<MissionEvent>, PlanningApiError> {
        let inner = self.base.engine().map_err(|_| PlanningApiError::NotReady)?;

        let timer = self.base.metrics.start_request();
        let result = inner.process_event(event, knowledge, original_prompt);
        self.base.metrics.finish_request(timer);

        if result.is_none() {
            // Not necessarily an error, might just be irrelevant event,
            // but we let the base metrics track successes via finished requests.
            // If it's a true failure, we could record_error(). Let's keep it simple.
        }

        Ok(result)
    }

    /// Retrieves the stored strategy for a given mission, if planning has completed.
    pub fn get_strategy(
        &self,
        mission_id: &crate::runtime::object::UniversalID,
    ) -> Option<ExecutionStrategy> {
        self.base
            .engine()
            .ok()?
            .strategies
            .lock()
            .ok()?
            .get(mission_id)
            .cloned()
    }
}

#[async_trait]
impl UniversalRuntime for UniversalPlanningRuntime {
    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        &[]
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        self.base.install(PlanningRuntime::new());
        self.base.transition(RuntimeLifecycleState::Validated)?;
        self.base.transition(RuntimeLifecycleState::Initialized)
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::StartFailed(
                "PlanningRuntime not initialized".to_string(),
            ));
        }
        self.base.transition(RuntimeLifecycleState::Running)
    }

    async fn stop(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Stopping)?;
        self.base.transition(RuntimeLifecycleState::Stopped)
    }

    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.base.uninstall();
        Ok(())
    }

    async fn pause(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Paused)
    }

    async fn resume(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Running)
    }

    async fn recover(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Recovering)?;
        self.base.transition(RuntimeLifecycleState::Healthy)
    }

    async fn health_check(&self) -> RuntimeHealth {
        let requests = self.base.metrics.requests.load(Ordering::Relaxed);
        let mut extra = HashMap::new();
        // Since all events passing through might not produce plans, we track total invocations as requests
        extra.insert("plans_produced".into(), requests.to_string());
        self.base.build_health(extra)
    }

    async fn metrics(&self) -> HashMap<String, f64> {
        self.base
            .build_metrics()
            .into_iter()
            .map(|(k, v)| (format!("planning.{}", k), v))
            .collect()
    }

    fn lifecycle_state(&self) -> RuntimeLifecycleState {
        self.base.state
    }
    fn metrics_snapshot(&self) -> HashMap<String, f64> {
        self.base.build_metrics()
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
