#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RuntimeMetrics {
    pub runtime_name: String,
    pub duration_ms: u64,
    pub memory_bytes: u64,
    pub cpu_usage_percent: f32,
    pub rule_count: usize,
    pub facts_consumed: usize,
    pub rules_executed: usize,
    pub hypotheses_produced: usize,
    pub alternatives_produced: usize,
    pub confidence: f32,
    pub decision_complexity: usize,
    pub replay_hash: String,
}

pub trait MetricsEmitter: Send + Sync {
    fn emit(&self, metrics: RuntimeMetrics);
}

pub struct TelemetryMetricsEmitter;

impl Default for TelemetryMetricsEmitter {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryMetricsEmitter {
    pub fn new() -> Self {
        Self
    }
}

impl MetricsEmitter for TelemetryMetricsEmitter {
    fn emit(&self, _metrics: RuntimeMetrics) {
        // In a real system, this would emit to a central telemetry service.
        // For deterministic replays, it might just append to an in-memory or journaled log.
    }
}
