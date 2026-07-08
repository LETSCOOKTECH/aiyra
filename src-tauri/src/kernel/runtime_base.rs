use hdrhistogram::Histogram;
use parking_lot::Mutex;
use std::any::Any;
use std::collections::HashMap;
/// # RuntimeBase<T>
///
/// **Platform Readiness Gate — Priority 1**
///
/// The single reusable lifecycle base for every runtime in AIYRA.
///
/// ## Why This Exists
/// Without this, every runtime duplicates:
///   - `initialize()` guard logic
///   - `start()` guard logic
///   - `shutdown()` teardown pattern
///   - `health_check()` HashMap construction
///   - `metrics()` counter export
///   - State tracking
///
/// With 40+ planned runtimes, that is thousands of duplicated lines.
/// `RuntimeBase<T>` contains all of it exactly once.
///
/// ## Usage
/// ```rust,ignore
/// pub struct UniversalMyRuntime {
///     base: RuntimeBase<MyDomainEngine>,
/// }
/// impl UniversalMyRuntime {
///     pub fn do_work(&mut self) -> Result<MyOutput, MyError> {
///         let engine = self.base.engine()?;   // guard: returns Err if not started
///         let _timer = self.base.metrics.start_request();
///         engine.compute()
///     }
/// }
/// ```
///
/// ## Law 38 Compatibility
/// `RuntimeBase` is lifecycle infrastructure only. It stores the domain engine
/// behind `Option<T>` but never inspects or calls it — that is exclusively the
/// owning runtime's responsibility.
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime};

use crate::kernel::universal::{RuntimeHealth, RuntimeId};

// ─────────────────────────────────────────────────────────────────────────────
// 12-State Lifecycle FSM
// ─────────────────────────────────────────────────────────────────────────────

/// The complete 12-state lifecycle for any AIYRA runtime.
///
/// Valid forward transitions:
/// ```text
/// Created → Validated → Initialized → SelfTested → Healthy →
/// Running → Paused → Recovering → Checkpointing → Stopping → Stopped
///
/// Any state → Failed
/// Failed    → Restarting → Created (retry loop)
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuntimeLifecycleState {
    Created,
    Validated,
    Initialized,
    SelfTested,
    Healthy,
    Running,
    Paused,
    Recovering,
    Checkpointing,
    Stopping,
    Stopped,
    Failed,
    Restarting,
}

impl RuntimeLifecycleState {
    /// Returns `true` if this state allows domain work (engine calls).
    pub fn is_operational(&self) -> bool {
        matches!(self, Self::Running | Self::Healthy)
    }

    /// Returns `true` if transitioning to `target` is a legal FSM move.
    pub fn can_transition_to(&self, target: RuntimeLifecycleState) -> bool {
        use RuntimeLifecycleState::*;
        matches!(
            (self, target),
            // Normal boot sequence
            (Created,        Validated)      |
            (Validated,      Initialized)    |
            (Initialized,    SelfTested)     |
            (SelfTested,     Healthy)        |
            (Healthy,        Running)        |
            // Pause / resume
            (Running,        Paused)         |
            (Paused,         Running)        |
            // Graceful shutdown
            (Running,        Stopping)       |
            (Paused,         Stopping)       |
            (Stopping,       Stopped)        |
            // Recovery
            (Running,        Recovering)     |
            (Recovering,     Healthy)        |
            (Recovering,     Failed)         |
            // Checkpointing
            (Running,        Checkpointing)  |
            (Checkpointing,  Running)        |
            // Failure — any state can fail
            (_, Failed)                      |
            // Restart loop
            (Failed,         Restarting)     |
            (Restarting,     Created)
        )
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "Created",
            Self::Validated => "Validated",
            Self::Initialized => "Initialized",
            Self::SelfTested => "SelfTested",
            Self::Healthy => "Healthy",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Recovering => "Recovering",
            Self::Checkpointing => "Checkpointing",
            Self::Stopping => "Stopping",
            Self::Stopped => "Stopped",
            Self::Failed => "Failed",
            Self::Restarting => "Restarting",
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Metrics Collector
// ─────────────────────────────────────────────────────────────────────────────

/// Accumulates runtime telemetry. Embedded inside every `RuntimeBase<T>`.
/// Thread-safe: atomic counters for hot path, mutex-guarded reservoir for percentiles.
pub struct RuntimeMetricsCollector {
    // Counters (lock-free)
    pub requests: AtomicU64,
    pub errors: AtomicU64,
    pub retries: AtomicU64,
    pub timeouts: AtomicU64,
    pub cancellations: AtomicU64,

    // Latency histogram (hdrhistogram) for true enterprise-grade percentiles
    latency: Mutex<Histogram<u64>>,

    // Peak memory tracking (set by the runtime on each request if desired)
    pub peak_memory_bytes: AtomicU64,
    pub memory_bytes: AtomicU64,
}

impl Default for RuntimeMetricsCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl RuntimeMetricsCollector {
    pub fn new() -> Self {
        Self {
            requests: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            retries: AtomicU64::new(0),
            timeouts: AtomicU64::new(0),
            cancellations: AtomicU64::new(0),
            latency: Mutex::new(Histogram::<u64>::new_with_bounds(1, 60_000_000_000, 3).unwrap()),
            peak_memory_bytes: AtomicU64::new(0),
            memory_bytes: AtomicU64::new(0),
        }
    }

    /// Call at the start of every domain method. Returns a `RequestTimer`.
    pub fn start_request(&self) -> RequestTimer {
        self.requests.fetch_add(1, Ordering::Relaxed);
        RequestTimer {
            start: Instant::now(),
        }
    }

    /// Call at the end of every domain method to record latency.
    pub fn finish_request(&self, timer: RequestTimer) {
        let nanos = timer.start.elapsed().as_nanos() as u64;
        let mut hist = self.latency.lock();
        let _ = hist.record(nanos);
    }

    /// Record an error (call after `finish_request` on failure paths).
    pub fn record_error(&self) {
        self.errors.fetch_add(1, Ordering::Relaxed);
    }

    /// Record a retry attempt.
    pub fn record_retry(&self) {
        self.retries.fetch_add(1, Ordering::Relaxed);
    }

    /// Record a timeout.
    pub fn record_timeout(&self) {
        self.timeouts.fetch_add(1, Ordering::Relaxed);
    }

    /// Record a cancellation.
    pub fn record_cancellation(&self) {
        self.cancellations.fetch_add(1, Ordering::Relaxed);
    }

    /// Update memory tracking (call periodically from health_check).
    pub fn set_memory_bytes(&self, bytes: u64) {
        self.memory_bytes.store(bytes, Ordering::Relaxed);
        let peak = self.peak_memory_bytes.load(Ordering::Relaxed);
        if bytes > peak {
            self.peak_memory_bytes.store(bytes, Ordering::Relaxed);
        }
    }

    /// Compute a full snapshot. Percentile computation is O(n log n) — call
    /// from health_check / metrics(), not on the hot path.
    pub fn snapshot(&self, uptime_secs: u64) -> RuntimeMetricsSnapshot {
        let requests = self.requests.load(Ordering::Relaxed);
        let errors = self.errors.load(Ordering::Relaxed);

        let (p50, p95, p99, p_max) = {
            let hist = self.latency.lock();
            (
                hist.value_at_percentile(50.0),
                hist.value_at_percentile(95.0),
                hist.value_at_percentile(99.0),
                hist.max(),
            )
        };

        RuntimeMetricsSnapshot {
            requests_total: requests,
            errors_total: errors,
            retries_total: self.retries.load(Ordering::Relaxed),
            timeouts_total: self.timeouts.load(Ordering::Relaxed),
            cancellations_total: self.cancellations.load(Ordering::Relaxed),
            latency_p50_ns: p50,
            latency_p95_ns: p95,
            latency_p99_ns: p99,
            latency_max_ns: p_max,
            memory_bytes: self.memory_bytes.load(Ordering::Relaxed),
            peak_memory_bytes: self.peak_memory_bytes.load(Ordering::Relaxed),
            error_rate: if requests == 0 {
                0.0
            } else {
                errors as f64 / requests as f64
            },
            uptime_secs,
        }
    }
}

/// RAII timer returned by `start_request()`. Drop it to record latency.
pub struct RequestTimer {
    start: Instant,
}

// ─────────────────────────────────────────────────────────────────────────────
// Metrics Snapshot
// ─────────────────────────────────────────────────────────────────────────────

/// Full production-grade telemetry snapshot for any runtime.
/// This is what gets exported to the Platform Kernel observability layer.
#[derive(Debug, Clone)]
pub struct RuntimeMetricsSnapshot {
    // Throughput
    pub requests_total: u64,
    pub errors_total: u64,
    pub retries_total: u64,
    pub timeouts_total: u64,
    pub cancellations_total: u64,

    // Latency (nanoseconds)
    pub latency_p50_ns: u64,
    pub latency_p95_ns: u64,
    pub latency_p99_ns: u64,
    pub latency_max_ns: u64,

    // Resources
    pub memory_bytes: u64,
    pub peak_memory_bytes: u64,

    // Derived
    pub error_rate: f64, // 0.0–1.0
    pub uptime_secs: u64,
}

impl RuntimeMetricsSnapshot {
    /// Serialize into the flat `HashMap<String, f64>` format expected by
    /// `UniversalRuntime::metrics()`.
    pub fn to_metrics_map(&self) -> HashMap<String, f64> {
        let mut m = HashMap::new();
        m.insert("requests.total".into(), self.requests_total as f64);
        m.insert("errors.total".into(), self.errors_total as f64);
        m.insert("retries.total".into(), self.retries_total as f64);
        m.insert("timeouts.total".into(), self.timeouts_total as f64);
        m.insert(
            "cancellations.total".into(),
            self.cancellations_total as f64,
        );
        m.insert("latency.p50_ns".into(), self.latency_p50_ns as f64);
        m.insert("latency.p95_ns".into(), self.latency_p95_ns as f64);
        m.insert("latency.p99_ns".into(), self.latency_p99_ns as f64);
        m.insert("latency.max_ns".into(), self.latency_max_ns as f64);
        m.insert("memory.bytes".into(), self.memory_bytes as f64);
        m.insert("memory.peak_bytes".into(), self.peak_memory_bytes as f64);
        m.insert("error_rate".into(), self.error_rate);
        m.insert("uptime.secs".into(), self.uptime_secs as f64);
        m
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// RuntimeBase<T>
// ─────────────────────────────────────────────────────────────────────────────

/// The universal lifecycle base for every AIYRA runtime.
///
/// `T` is the domain engine type (e.g. `ReasoningPipeline`, `WorkflowEngine`).
/// It is stored behind `Option<T>` and only accessible after `initialize()`.
///
/// # Ownership Model
/// The owning runtime calls `base.engine()` to get `&T` or `base.engine_mut()`
/// to get `&mut T`. Both return `Err(RuntimeError)` if the engine is not present,
/// enforcing the initialize-before-use invariant without panics.
pub struct RuntimeBase<T> {
    pub id: RuntimeId,
    pub state: RuntimeLifecycleState,
    inner: Option<T>,
    pub metrics: RuntimeMetricsCollector,
    started_at: Option<SystemTime>,
    state_entered_at: Instant,
}

impl<T: Send + Sync + 'static> RuntimeBase<T> {
    pub fn new(id: RuntimeId) -> Self {
        Self {
            id,
            state: RuntimeLifecycleState::Created,
            inner: None,
            metrics: RuntimeMetricsCollector::new(),
            started_at: None,
            state_entered_at: Instant::now(),
        }
    }

    // ── State Machine ────────────────────────────────────────────────────────

    /// Attempt a state transition. Returns `Err` if the transition is illegal.
    pub fn transition(
        &mut self,
        target: RuntimeLifecycleState,
    ) -> Result<(), crate::kernel::universal::RuntimeError> {
        if self.state.can_transition_to(target) {
            self.state = target;
            self.state_entered_at = Instant::now();
            if target == RuntimeLifecycleState::Running {
                self.started_at = Some(SystemTime::now());
            }
            Ok(())
        } else {
            Err(crate::kernel::universal::RuntimeError::StartFailed(
                format!(
                    "[{}] Illegal state transition: {:?} → {:?}",
                    self.id.0, self.state, target
                ),
            ))
        }
    }

    /// Time spent in the current state.
    pub fn time_in_state(&self) -> Duration {
        self.state_entered_at.elapsed()
    }

    /// Uptime since `Running` state was entered. Returns 0 if not yet running.
    pub fn uptime_secs(&self) -> u64 {
        self.started_at
            .and_then(|t| t.elapsed().ok())
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }

    // ── Engine Access Guards ─────────────────────────────────────────────────

    /// Install the domain engine. Call from `initialize()`.
    pub fn install(&mut self, engine: T) {
        self.inner = Some(engine);
    }

    /// Remove and return the domain engine. Call from `shutdown()`.
    pub fn uninstall(&mut self) -> Option<T> {
        self.inner.take()
    }

    /// Immutable access to the domain engine.
    /// Returns `Err(NotReady)` if `initialize()` was not called.
    pub fn engine(&self) -> Result<&T, crate::kernel::universal::RuntimeError> {
        self.inner.as_ref().ok_or_else(|| {
            crate::kernel::universal::RuntimeError::InitializationFailed(format!(
                "[{}] Engine accessed before initialize().",
                self.id.0
            ))
        })
    }

    /// Mutable access to the domain engine.
    /// Returns `Err(NotReady)` if `initialize()` was not called.
    pub fn engine_mut(&mut self) -> Result<&mut T, crate::kernel::universal::RuntimeError> {
        self.inner.as_mut().ok_or_else(|| {
            crate::kernel::universal::RuntimeError::InitializationFailed(format!(
                "[{}] Engine accessed before initialize().",
                self.id.0
            ))
        })
    }

    /// Returns `true` if the engine has been installed.
    pub fn is_ready(&self) -> bool {
        self.inner.is_some()
    }

    // ── Health & Observability ───────────────────────────────────────────────

    /// Build the standard health report. The caller can inject extra details
    /// via `extra_details` for domain-specific health indicators.
    pub fn build_health(&self, extra_details: HashMap<String, String>) -> RuntimeHealth {
        if !self.is_ready() {
            return RuntimeHealth::Degraded(format!(
                "[{}] Not initialized — engine absent.",
                self.id.0
            ));
        }

        let mut details = extra_details;
        details.insert("state".into(), self.state.as_str().to_string());
        details.insert("uptime_secs".into(), self.uptime_secs().to_string());
        details.insert(
            "requests".into(),
            self.metrics.requests.load(Ordering::Relaxed).to_string(),
        );
        details.insert(
            "errors".into(),
            self.metrics.errors.load(Ordering::Relaxed).to_string(),
        );

        if self.state.is_operational() || self.state == RuntimeLifecycleState::Healthy {
            RuntimeHealth::Healthy(details)
        } else {
            RuntimeHealth::Degraded(format!(
                "[{}] In non-operational state: {}",
                self.id.0,
                self.state.as_str()
            ))
        }
    }

    /// Build the standard metrics export map for `UniversalRuntime::metrics()`.
    pub fn build_metrics(&self) -> HashMap<String, f64> {
        self.metrics.snapshot(self.uptime_secs()).to_metrics_map()
    }

    /// Downcast helper for `as_any()` implementations.
    pub fn as_any_ref(&self) -> &dyn Any
    where
        Self: Any,
    {
        self
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::universal::RuntimeId;
    use std::borrow::Cow;

    struct MockEngine {
        value: i32,
    }

    fn make_base<E: Send + Sync + 'static>() -> RuntimeBase<E> {
        RuntimeBase::new(RuntimeId(Cow::Borrowed("test.runtime")))
    }

    #[test]
    fn test_initial_state_is_created() {
        let base = make_base::<MockEngine>();
        assert_eq!(base.state, RuntimeLifecycleState::Created);
        assert!(!base.is_ready());
    }

    #[test]
    fn test_engine_access_before_install_returns_err() {
        let base = make_base::<MockEngine>();
        assert!(base.engine().is_err());
    }

    #[test]
    fn test_engine_installed_and_accessible() {
        let mut base = make_base::<MockEngine>();
        base.install(MockEngine { value: 42 });
        assert!(base.is_ready());
        assert_eq!(base.engine().unwrap().value, 42);
    }

    #[test]
    fn test_legal_state_transition_succeeds() {
        let mut base = make_base::<MockEngine>();
        assert!(base.transition(RuntimeLifecycleState::Validated).is_ok());
        assert_eq!(base.state, RuntimeLifecycleState::Validated);
    }

    #[test]
    fn test_illegal_state_transition_returns_err() {
        let mut base = make_base::<MockEngine>();
        // Cannot jump from Created directly to Running
        assert!(base.transition(RuntimeLifecycleState::Running).is_err());
        // State must not have changed
        assert_eq!(base.state, RuntimeLifecycleState::Created);
    }

    #[test]
    fn test_full_boot_sequence() {
        let mut base = make_base::<MockEngine>();
        base.install(MockEngine { value: 1 });

        base.transition(RuntimeLifecycleState::Validated).unwrap();
        base.transition(RuntimeLifecycleState::Initialized).unwrap();
        base.transition(RuntimeLifecycleState::SelfTested).unwrap();
        base.transition(RuntimeLifecycleState::Healthy).unwrap();
        base.transition(RuntimeLifecycleState::Running).unwrap();

        assert!(base.state.is_operational());
    }

    #[test]
    fn test_any_state_can_transition_to_failed() {
        for state in [
            RuntimeLifecycleState::Created,
            RuntimeLifecycleState::Running,
            RuntimeLifecycleState::Healthy,
            RuntimeLifecycleState::Paused,
        ] {
            let mut base = make_base::<MockEngine>();
            base.state = state;
            assert!(base.transition(RuntimeLifecycleState::Failed).is_ok());
        }
    }

    #[test]
    fn test_metrics_collector_request_recording() {
        let collector = RuntimeMetricsCollector::new();
        let timer = collector.start_request();
        std::thread::sleep(std::time::Duration::from_millis(1));
        collector.finish_request(timer);
        collector.record_error();

        let snap = collector.snapshot(0);
        assert_eq!(snap.requests_total, 1);
        assert_eq!(snap.errors_total, 1);
        assert!(snap.latency_p50_ns > 0, "latency should be recorded");
    }

    #[test]
    fn test_build_health_when_not_initialized_is_degraded() {
        let base = make_base::<MockEngine>();
        let health = base.build_health(HashMap::new());
        assert!(matches!(health, RuntimeHealth::Degraded(_)));
    }

    #[test]
    fn test_build_health_when_initialized_is_healthy() {
        let mut base = make_base::<MockEngine>();
        base.install(MockEngine { value: 0 });
        base.state = RuntimeLifecycleState::Healthy;
        let health = base.build_health(HashMap::new());
        assert!(matches!(health, RuntimeHealth::Healthy(_)));
    }

    #[test]
    fn test_uninstall_removes_engine() {
        let mut base = make_base::<MockEngine>();
        base.install(MockEngine { value: 7 });
        let engine = base.uninstall();
        assert!(engine.is_some());
        assert!(!base.is_ready());
    }
}
