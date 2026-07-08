use async_trait::async_trait;
/// # UniversalVerificationRuntime
///
/// **Architecture Position**: Intelligence Platform (Layer 2 — Pure, Law 38 Enforced)
///
/// Verifies the outcome of an executed plan against declared success criteria.
/// If verification fails, it triggers the repair loop (up to `max_repairs` times).
/// This runtime performs only I/O-free criterion evaluation on supplied paths.
///
/// **Platform Readiness Gate — Phase 1**:
///   - Now built on `RuntimeBase<VerificationRuntime>`.
///   - 12-state FSM, p50/p95/p99 latency on `verify()`, delegated health/metrics.
///   - Zero duplicate lifecycle boilerplate.
use std::any::Any;
use std::collections::HashMap;
use std::sync::atomic::Ordering;

use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::criteria::SuccessCriteria;
use crate::intelligence::verification::runtime::VerificationRuntime;
use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

/// Errors that can be returned from the verification API surface.
#[derive(Debug)]
pub enum VerificationApiError {
    NotReady,
    MaxRepairsExceeded,
}

pub struct UniversalVerificationRuntime {
    base: RuntimeBase<VerificationRuntime>,
}

impl RuntimeFactory for UniversalVerificationRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.intelligence.verification",
            ))),
        }
    }
}

impl UniversalVerificationRuntime {
    /// Evaluates a mission execution outcome against its success criteria.
    ///
    /// Returns the resulting `MissionEvent` (VerificationPassed, Repairing, or VerificationFailed),
    /// or `None` if the event does not match the expected trigger state.
    ///
    /// Law 38: The only side effect permitted here is checking file existence on the local
    /// filesystem (read-only). No writes, no network, no model calls.
    pub fn verify(
        &mut self,
        event: &MissionEvent,
        criteria: Vec<SuccessCriteria>,
    ) -> Result<Option<MissionEvent>, VerificationApiError> {
        let inner = self
            .base
            .engine()
            .map_err(|_| VerificationApiError::NotReady)?;

        let timer = self.base.metrics.start_request();
        let result = inner.process_event(event, criteria);
        self.base.metrics.finish_request(timer);

        if let Some(ref evt) = result {
            use crate::intelligence::shared::models::MissionStatus;
            if let MissionEvent::MissionStatusChanged { new_status, .. } = evt {
                if *new_status == MissionStatus::VerificationFailed {
                    self.base.metrics.record_error();
                }
            }
        }

        Ok(result)
    }
}

#[async_trait]
impl UniversalRuntime for UniversalVerificationRuntime {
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
        // Default max_repairs of 3 — configurable in future via RuntimeConfig.
        self.base.install(VerificationRuntime::new(3));
        self.base.transition(RuntimeLifecycleState::Initialized)
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::StartFailed(
                "VerificationRuntime not initialized".to_string(),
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
        let passed = requests.saturating_sub(errors);

        let mut extra = HashMap::new();
        extra.insert("verifications_passed".into(), passed.to_string());
        extra.insert("verifications_failed".into(), errors.to_string());
        self.base.build_health(extra)
    }

    async fn metrics(&self) -> HashMap<String, f64> {
        let mut base_metrics = self.base.build_metrics();

        let reqs = base_metrics.get("requests").copied().unwrap_or(0.0);
        let errs = base_metrics.get("errors").copied().unwrap_or(0.0);
        let pass_rate = if reqs == 0.0 {
            1.0
        } else {
            (reqs - errs) / reqs
        };

        base_metrics.insert("pass_rate".to_string(), pass_rate);

        base_metrics
            .into_iter()
            .map(|(k, v)| (format!("verification.{}", k), v))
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
