use std::collections::HashMap;

pub struct MetricsRuntime {
    counters: std::sync::RwLock<HashMap<String, u64>>,
    gauges: std::sync::RwLock<HashMap<String, f64>>,
}

impl Default for MetricsRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsRuntime {
    pub fn new() -> Self {
        Self {
            counters: std::sync::RwLock::new(HashMap::new()),
            gauges: std::sync::RwLock::new(HashMap::new()),
        }
    }

    pub fn increment(&self, metric_name: &str) {
        let mut counters = self.counters.write().unwrap();
        *counters.entry(metric_name.to_string()).or_insert(0) += 1;
    }

    pub fn set_gauge(&self, metric_name: &str, value: f64) {
        let mut gauges = self.gauges.write().unwrap();
        gauges.insert(metric_name.to_string(), value);
    }
}
