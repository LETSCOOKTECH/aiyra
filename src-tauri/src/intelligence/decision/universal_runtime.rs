use async_trait::async_trait;
/// # UniversalDecisionRuntime
///
/// **Architecture Position**: Intelligence Platform (Layer 2 — Pure, Law 38 Enforced)
///
/// Receives a `PlanCreated` mission event and emits a `DecisionApproved` event after
/// deterministic approval validation. In the future, this will be expanded with
/// multi-criteria approval, policy engine checks, and human-in-the-loop gates.
///
/// **Platform Readiness Gate — Phase 1**:
///   - Now built on `RuntimeBase<DecisionRuntime>`.
///   - 12-state FSM, p50/p95/p99 latency on `decide()`, delegated health/metrics.
///   - Zero duplicate lifecycle boilerplate.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use crate::intelligence::decision::runtime::DecisionRuntime;
use crate::intelligence::mission::events::MissionEvent;
use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

/// Errors that can be returned from the decision API surface.
#[derive(Debug)]
pub enum DecisionApiError {
    NotReady,
    DecisionRejected(String),
}

pub struct UniversalDecisionRuntime {
    base: RuntimeBase<DecisionRuntime>,
}

impl RuntimeFactory for UniversalDecisionRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.intelligence.decision",
            ))),
        }
    }
}

impl UniversalDecisionRuntime {
    /// Routes a mission event through the deterministic decision gate.
    ///
    /// Law 38: Pure event transformation — no I/O, no network, no model calls.
    pub fn decide(
        &mut self,
        event: &MissionEvent,
    ) -> Result<Option<MissionEvent>, DecisionApiError> {
        let inner = self.base.engine().map_err(|_| DecisionApiError::NotReady)?;
        let timer = self.base.metrics.start_request();
        let result = inner.process_event(event);
        self.base.metrics.finish_request(timer);

        if let Some(ref evt) = result {
            use crate::intelligence::shared::models::MissionStatus;
            if let MissionEvent::MissionStatusChanged { new_status, .. } = evt {
                if *new_status != MissionStatus::DecisionApproved {
                    self.base.metrics.record_error();
                }
            }
        }
        Ok(result)
    }
}

#[async_trait]
impl UniversalRuntime for UniversalDecisionRuntime {
    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        &[]
    }

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        self.base.install(DecisionRuntime::new());
        self.base.transition(RuntimeLifecycleState::Initialized)
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::StartFailed(
                "DecisionRuntime not initialized".to_string(),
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
        let errors = self.base.metrics.errors.load(Ordering::Relaxed);
        let mut extra = HashMap::new();
        extra.insert(
            "decisions_approved".into(),
            (requests.saturating_sub(errors)).to_string(),
        );
        extra.insert("decisions_rejected".into(), errors.to_string());
        self.base.build_health(extra)
    }

    async fn metrics(&self) -> HashMap<String, f64> {
        self.base
            .build_metrics()
            .into_iter()
            .map(|(k, v)| (format!("decision.{}", k), v))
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
