use serde::{Deserialize, Serialize};

/// Represents the exhaustive state of the OS required to resume exactly without full replay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStateSnapshot {
    pub sequence_id: u64,
    pub timestamp: i64,

    // Core UniversalRuntime States
    pub kernel_state_hash: String,
    pub context_tree_hash: String,
    pub graph_topology_hash: String,

    // In-Flight and Active State
    pub scheduler_queue: Vec<crate::runtime::object::UniversalID>, // Pending DAG Nodes
    pub active_workers: Vec<WorkerStateSnapshot>,
    pub reserved_resources: std::collections::HashMap<String, u64>,
    pub running_tasks: Vec<crate::runtime::object::UniversalID>,
    pub execution_stack: Vec<String>, // Function or execution frames

    pub journal_cursor: u64,

    // Deterministic state restoration
    pub execution_seed: String,
    pub logical_clock_tick: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerStateSnapshot {
    pub worker_id: String,
    pub current_task_id: Option<crate::runtime::object::UniversalID>,
    pub state: String, // "Idle", "Busy", etc.
}

impl ExecutionStateSnapshot {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sequence_id: u64,
        kernel_state_hash: String,
        context_tree_hash: String,
        graph_topology_hash: String,
        scheduler_queue: Vec<crate::runtime::object::UniversalID>,
        active_workers: Vec<WorkerStateSnapshot>,
        reserved_resources: std::collections::HashMap<String, u64>,
        running_tasks: Vec<crate::runtime::object::UniversalID>,
        execution_stack: Vec<String>,
        journal_cursor: u64,
        execution_seed: String,
        logical_clock_tick: u64,
    ) -> Self {
        Self {
            sequence_id,
            timestamp: crate::runtime::clock::ClockRuntime::now().timestamp_millis(),
            kernel_state_hash,
            context_tree_hash,
            graph_topology_hash,
            scheduler_queue,
            active_workers,
            reserved_resources,
            running_tasks,
            execution_stack,
            journal_cursor,
            execution_seed,
            logical_clock_tick,
        }
    }
}
