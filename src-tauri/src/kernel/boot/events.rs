use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BootEvent {
    BootStarted,
    PlannerFinished { node_count: usize },
    BudgetReserved { bytes: usize },
    TransactionStarted { id: String },
    ExecutionStarted { node_id: String },
    ExecutionFinished { node_id: String, duration_ms: u64 },
    TransactionCommitted { id: String },
    BootCompleted { total_duration_ms: u64 },
    BootFailed { reason: String },
}
