use serde::{Deserialize, Serialize};

/// Lightweight observability struct for deep execution tracking.
/// Later powers debugging, replay, visualization, performance profiling, and AI self-analysis.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionRecord {
    pub mission_id: Option<String>,
    pub workflow_id: Option<String>,
    pub saga_id: String,
    pub step_id: String,
    pub runtime_id: String,
    pub capability: Option<String>,
    pub start_time: u64,
    pub end_time: Option<u64>,
    pub attempt: u32,
    pub verification: bool,
    pub journal_offset: Option<u64>,
    pub artifact_ids: Vec<String>,
    pub parent_step: Option<String>,
    pub child_steps: Vec<String>,

    pub cost: f64,
    pub resource_usage: ResourceUsage,
}

impl Default for ExecutionRecord {
    fn default() -> Self {
        Self {
            mission_id: None,
            workflow_id: None,
            saga_id: String::new(),
            step_id: String::new(),
            runtime_id: String::new(),
            capability: None,
            start_time: crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64,
            end_time: None,
            attempt: 1,
            verification: false,
            journal_offset: None,
            artifact_ids: Vec::new(),
            parent_step: None,
            child_steps: Vec::new(),
            cost: 0.0,
            resource_usage: ResourceUsage::default(),
        }
    }
}

/// Tracking of physical and abstract resource limits.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ResourceUsage {
    pub cpu_ms: u64,
    pub ram_bytes: u64,
    pub gpu_ms: u64,
    pub vram_bytes: u64,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub disk_bytes: u64,
    pub network_bytes: u64,
}
