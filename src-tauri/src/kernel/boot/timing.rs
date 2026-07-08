use std::collections::HashMap;
use tokio::time::Instant;

pub struct BootTimingAnalyzer {
    marks: HashMap<String, Instant>,
    durations: HashMap<String, std::time::Duration>,
}

impl BootTimingAnalyzer {
    pub fn new() -> Self {
        Self {
            marks: HashMap::new(),
            durations: HashMap::new(),
        }
    }

    pub async fn mark_start(&mut self, phase: &str) {
        self.marks.insert(phase.to_string(), Instant::now());
    }

    pub async fn mark_end(&mut self, phase: &str) {
        if let Some(start) = self.marks.get(phase) {
            let duration = start.elapsed();
            self.durations.insert(phase.to_string(), duration);
        }
    }
}
