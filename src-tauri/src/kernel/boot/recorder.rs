use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub struct RecorderEvent {
    pub timestamp_ms: u64,
    pub subsystem: String,
    pub event_type: String,
    pub details: String,
}

pub struct BootEventRecorder {
    events: Arc<RwLock<Vec<RecorderEvent>>>,
}

impl Default for BootEventRecorder {
    fn default() -> Self {
        Self::new()
    }
}

impl BootEventRecorder {
    pub fn new() -> Self {
        Self {
            events: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn record(&self, subsystem: &str, event_type: &str, details: &str) {
        let mut lock = self.events.write().await;
        lock.push(RecorderEvent {
            timestamp_ms: crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as u64,
            subsystem: subsystem.to_string(),
            event_type: event_type.to_string(),
            details: details.to_string(),
        });
    }

    pub async fn flush_to_sqlite(&self) {
        // Post-boot analytics dump
        // In RRL-5 this will connect to the `sqlx` telemetry database
        let _events = self.events.read().await;
        // e.g. sqlx::query!("INSERT INTO boot_events ...")
    }
}
