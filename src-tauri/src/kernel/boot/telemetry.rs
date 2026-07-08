use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct TelemetrySpan {
    pub name: String,
    pub start_time: Instant,
    pub end_time: Option<Instant>,
}

pub struct BootTelemetry {
    spans: Arc<RwLock<HashMap<String, TelemetrySpan>>>,
}

impl Default for BootTelemetry {
    fn default() -> Self {
        Self::new()
    }
}

impl BootTelemetry {
    pub fn new() -> Self {
        Self {
            spans: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn start_span(&self, name: &str) {
        let mut lock = self.spans.write().await;
        lock.insert(
            name.to_string(),
            TelemetrySpan {
                name: name.to_string(),
                start_time: Instant::now(),
                end_time: None,
            },
        );
    }

    pub async fn end_span(&self, name: &str) {
        let mut lock = self.spans.write().await;
        if let Some(span) = lock.get_mut(name) {
            span.end_time = Some(Instant::now());
        }
    }

    pub async fn record_span(&self, name: &str, duration_ms: u64) {
        let mut lock = self.spans.write().await;
        let start = Instant::now() - std::time::Duration::from_millis(duration_ms);
        lock.insert(
            name.to_string(),
            TelemetrySpan {
                name: name.to_string(),
                start_time: start,
                end_time: Some(Instant::now()),
            },
        );
    }
}

pub struct BootProfiler {
    active: bool,
}

impl Default for BootProfiler {
    fn default() -> Self {
        Self::new()
    }
}

impl BootProfiler {
    pub fn new() -> Self {
        Self { active: false }
    }

    pub async fn start_profiling(&mut self) {
        self.active = true;
    }

    pub async fn stop_profiling(&mut self) {
        self.active = false;
    }
}
