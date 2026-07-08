use std::collections::HashMap;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct ResourceUsage {
    pub cpu_percent: f32,
    pub memory_bytes: u64,
    pub queue_length: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HealthStatus {
    Healthy,
    Degraded(String),
    Unhealthy(String),
    Crashed(String),
}

#[derive(Debug, Clone)]
pub struct Heartbeat {
    pub service_id: String,
    pub timestamp: Instant,
    pub usage: ResourceUsage,
    pub status: HealthStatus,
}

pub struct HealthMonitor {
    last_heartbeats: HashMap<String, Heartbeat>,
    timeout: Duration,
}

impl HealthMonitor {
    pub fn new(timeout: Duration) -> Self {
        Self {
            last_heartbeats: HashMap::new(),
            timeout,
        }
    }

    pub fn record_heartbeat(&mut self, heartbeat: Heartbeat) {
        self.last_heartbeats
            .insert(heartbeat.service_id.clone(), heartbeat);
    }

    pub fn check_health(&self) -> Vec<(String, HealthStatus)> {
        let now = Instant::now();
        let mut results = Vec::new();

        for (id, hb) in &self.last_heartbeats {
            match &hb.status {
                HealthStatus::Crashed(reason) => {
                    results.push((id.clone(), HealthStatus::Crashed(reason.clone())));
                }
                _ => {
                    if now.duration_since(hb.timestamp) > self.timeout {
                        results.push((
                            id.clone(),
                            HealthStatus::Unhealthy("Timeout: missing heartbeat".to_string()),
                        ));
                    } else {
                        results.push((id.clone(), hb.status.clone()));
                    }
                }
            }
        }

        results
    }

    pub fn get_usage(&self, service_id: &str) -> Option<ResourceUsage> {
        self.last_heartbeats
            .get(service_id)
            .map(|hb| hb.usage.clone())
    }
}
