use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemEvent {
    RuntimeStarted {
        runtime_id: String,
    },
    RuntimeStopped {
        runtime_id: String,
    },
    TaskSpawned {
        task_id: String,
        parent_id: Option<String>,
    },
    TaskCompleted {
        task_id: String,
        status: i32,
    },
    TaskFailed {
        task_id: String,
        error: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SystemCommand {
    StartRuntime { runtime_id: String },
    StopRuntime { runtime_id: String },
}
