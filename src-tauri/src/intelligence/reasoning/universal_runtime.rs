use async_trait::async_trait;
/// # UniversalReasoningRuntime
///
/// This is the OS-level entry point for all reasoning within AIYRA.
///
/// **Architecture Position**: Intelligence Platform (Layer 2 — Pure, Law 38 Enforced)
/// **Responsibilities**:
///   - Own and drive the deterministic `ReasoningPipeline`.
///   - Expose a stable `reason()` API to Platform Services and Execution Platform.
///   - Report lifecycle health and pipeline metrics to the Platform Kernel.
///   - Enforce Law 38: No side effects. No I/O. No model calls. Pure computation only.
///
/// **Platform Readiness Gate — Phase 1**:
///   - Now built on `RuntimeBase<ReasoningPipeline>`:
///     - 12-state lifecycle FSM enforced automatically.
///     - p50/p95/p99 latency tracking on every `reason()` call.
///     - Health, metrics, and state all delegated to `RuntimeBase`.
///   - Zero duplicate lifecycle boilerplate.
///
/// The reasoning pipeline is built from:
///   GoalAnalysis → FactSelection → HypothesisGeneration → ContradictionResolution
///   → AlternativeGeneration → Decision → ConfidenceEvaluation → PolicyValidation
///   → CapabilityValidation → StrategyGeneration → Reflection → Explanation
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use crate::intelligence::reasoning::models::AbstractStrategy;
use crate::intelligence::reasoning::pipeline::ReasoningPipeline;
use crate::intelligence::reasoning::repository::ReasoningRepository;
use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::object::id::UniversalID;
use crate::runtime::object::runtime::ObjectService;

// ─────────────────────────────────────────────────────────────────────────────
// Public API: Request / Response types for the Reasoning API surface.
// These are the ONLY types the outside world can use to interact with Reasoning.
// ─────────────────────────────────────────────────────────────────────────────

/// Input to the reasoning engine. Represents a mission's resolved intent.
#[derive(Debug, Clone)]
pub struct ReasoningRequest {
    pub mission_id: UniversalID,
    pub snapshot_id: UniversalID,
    /// The natural-language or structured intent string to reason about.
    pub intent: String,
    /// Deterministic logical clock value for this request (ensures replay safety).
    pub logical_timestamp: u64,
}

/// Output of the reasoning engine: the selected abstract strategy.
#[derive(Debug, Clone)]
pub struct ReasoningResult {
    pub strategy: AbstractStrategy,
}

/// Errors that can be returned from the reasoning API surface.
#[derive(Debug)]
pub enum ReasoningApiError {
    /// The pipeline is not yet initialized (start() not called).
    NotReady,
    /// The pipeline rejected the request (policy violation, missing capabilities, etc.).
    PipelineFailed(String),
}

// ─────────────────────────────────────────────────────────────────────────────
// Runtime Implementation
// ─────────────────────────────────────────────────────────────────────────────

/// AIYRA Universal Reasoning Runtime.
///
/// Built on `RuntimeBase<ReasoningPipeline>` — all lifecycle, FSM, and
/// observability infrastructure is provided by the base. This struct only
/// contains domain-specific logic.
pub struct UniversalReasoningRuntime {
    base: RuntimeBase<ReasoningPipeline>,
}

impl RuntimeFactory for UniversalReasoningRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.intelligence.reasoning",
            ))),
        }
    }
}

impl UniversalReasoningRuntime {
    /// The public reasoning API surface — the only way to invoke reasoning.
    ///
    /// # Law 38 Guarantee
    /// This method is pure: it performs no I/O, no memory writes, no external calls.
    /// It derives an `AbstractStrategy` deterministically from the given `ReasoningRequest`.
    ///
    /// # Observability
    /// Every call is timed via `RuntimeBase::metrics`. Latency (p50/p95/p99)
    /// is exported through `metrics()` and `metrics_snapshot()`.
    pub fn reason(
        &mut self,
        request: ReasoningRequest,
    ) -> Result<ReasoningResult, ReasoningApiError> {
        // Guard: engine must be present (i.e. initialize() must have been called).
        let pipeline = self
            .base
            .engine()
            .map_err(|_| ReasoningApiError::NotReady)?;

        let timer = self.base.metrics.start_request();

        let result = pipeline.execute_mission(
            request.mission_id,
            request.intent,
            request.snapshot_id,
            request.logical_timestamp,
        );

        self.base.metrics.finish_request(timer);

        match result {
            Ok(strategy) => Ok(ReasoningResult { strategy }),
            Err(msg) => {
                self.base.metrics.record_error();
                Err(ReasoningApiError::PipelineFailed(msg))
            }
        }
    }
}

#[async_trait]
impl UniversalRuntime for UniversalReasoningRuntime {
    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }

    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        // Reasoning has no upstream runtime dependencies — it is the source of truth.
        // It receives injected snapshots but does not depend on other runtimes at boot.
        &[]
    }

    // ── Lifecycle (delegated to RuntimeBase) ─────────────────────────────────

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        // Law 38: No network connections, no disk access, no model calls.
        // Construct the pipeline with an in-process ObjectService backed by transient in-memory database.
        let storage = crate::runtime::storage::StorageService::new_test().await;
        let data_platform = crate::kernel::data_platform::DataPlatform::new(storage);
        let handle = data_platform.state_handle();
        handle.initialize().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("Failed to init test state handle: {}", e))
        })?;

        let object_service = Arc::new(ObjectService::new(handle));
        let repository = Arc::new(ReasoningRepository::new(object_service));
        self.base.install(ReasoningPipeline::new(repository));
        self.base.transition(RuntimeLifecycleState::Initialized)
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        // Pre-initialization validation: nothing to validate structurally.
        Ok(())
    }

    async fn self_test(&self) -> Result<(), RuntimeError> {
        use crate::runtime::object::id::ObjectType;

        // Self-test uses a fresh pipeline to avoid contaminating the operational one.
        let storage = crate::runtime::storage::StorageService::new_test().await;
        let data_platform = crate::kernel::data_platform::DataPlatform::new(storage);
        let handle = data_platform.state_handle();
        handle.initialize().await.map_err(|e| {
            RuntimeError::SelfTestFailed(format!("Failed to init test state handle: {}", e))
        })?;

        let object_service = Arc::new(ObjectService::new(handle));
        let repository = Arc::new(ReasoningRepository::new(object_service));
        let pipeline = ReasoningPipeline::new(repository);

        let mission_id = UniversalID::new(ObjectType::Mission);
        let snapshot_id = UniversalID::new(ObjectType::Artifact);

        pipeline
            .execute_mission(
                mission_id,
                "SELF_TEST: verify reasoning pipeline integrity".to_string(),
                snapshot_id,
                0,
            )
            .map_err(|e| {
                RuntimeError::SelfTestFailed(format!("ReasoningPipeline self-test failed: {}", e))
            })?;

        Ok(())
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        // Guard: must have been initialized.
        if !self.base.is_ready() {
            return Err(RuntimeError::StartFailed(
                "ReasoningPipeline was not initialized. Call initialize() first.".to_string(),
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

    // ── Observability (delegated to RuntimeBase) ─────────────────────────────

    async fn health_check(&self) -> RuntimeHealth {
        let mut extra = HashMap::new();
        let requests = self
            .base
            .metrics
            .requests
            .load(std::sync::atomic::Ordering::Relaxed);
        let errors = self
            .base
            .metrics
            .errors
            .load(std::sync::atomic::Ordering::Relaxed);
        extra.insert(
            "success_rate".into(),
            if requests == 0 {
                "1.0".into()
            } else {
                format!("{:.3}", 1.0 - (errors as f64 / requests as f64))
            },
        );
        self.base.build_health(extra)
    }

    async fn metrics(&self) -> HashMap<String, f64> {
        // Prefix all metrics with the domain name for Prometheus/OTLP compatibility.
        let raw = self.base.build_metrics();
        raw.into_iter()
            .map(|(k, v)| (format!("reasoning.{}", k), v))
            .collect()
    }

    // ── RuntimeBase trait bridge ──────────────────────────────────────────────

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
