use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionStrategy {
    pub steps: Vec<StrategyStep>,
    pub hash: String,
}

impl ExecutionStrategy {
    pub fn compute_hash(&self) -> String {
        let mut clone = self.clone();
        clone.hash = String::new();
        crate::kernel::hash::CanonicalHash::canonical_hash(&clone)
    }
    pub fn update_hash(&mut self) {
        self.hash = self.compute_hash();
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StrategyStep {
    pub action: String,
    pub parameters: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutableTask {
    pub task_type: String, // e.g., "FilesystemWrite", "VerifyCriteria"
    pub payload: Value,
}

pub struct TaskFactory;

impl Default for TaskFactory {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskFactory {
    pub fn new() -> Self {
        Self
    }

    pub fn create_tasks(&self, strategy: &ExecutionStrategy) -> Vec<ExecutableTask> {
        let mut tasks = Vec::new();

        for step in &strategy.steps {
            if step.action == "WriteFile" {
                tasks.push(ExecutableTask {
                    task_type: "FilesystemWorker".to_string(),
                    payload: serde_json::json!({
                        "action": "write",
                        "path": step.parameters.get("path").unwrap_or(&Value::Null),
                        "content": step.parameters.get("content").unwrap_or(&Value::Null),
                    }),
                });
            } else if step.action == "GenerateReport" {
                tasks.push(ExecutableTask {
                    task_type: "ReportWorker".to_string(),
                    payload: step.parameters.clone(),
                });
            }
        }

        tasks
    }
}
