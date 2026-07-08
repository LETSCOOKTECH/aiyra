use crate::intelligence::shared::runtime::{Worker, WorkerResult};
use async_trait::async_trait;
use serde_json::Value;

pub struct FilesystemWorker;

impl Default for FilesystemWorker {
    fn default() -> Self {
        Self::new()
    }
}

impl FilesystemWorker {
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Worker for FilesystemWorker {
    async fn execute(&self, task_payload: Value) -> Result<WorkerResult, anyhow::Error> {
        let start = crate::kernel::deterministic::global_seed().now();

        let action = task_payload
            .get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let path = task_payload
            .get("path")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let content = task_payload
            .get("content")
            .and_then(|v| v.as_str())
            .unwrap_or("");

        let mut success = false;
        let mut stdout = String::new();
        let mut stderr = String::new();

        if action == "write" && !path.is_empty() {
            match std::fs::write(path, content) {
                Ok(_) => {
                    success = true;
                    stdout = format!("Successfully wrote to {}", path);
                }
                Err(e) => {
                    stderr = format!("Failed to write to {}: {}", path, e);
                }
            }
        } else {
            stderr = "Invalid action or path".to_string();
        }

        Ok(WorkerResult {
            success,
            outputs: serde_json::json!({ "path": path }),
            artifacts: vec![path.to_string()],
            duration: crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(start)
                .unwrap_or_default(),
            stdout,
            stderr,
            metrics: serde_json::json!({}),
            retryable: true,
            diagnostics: String::new(),
        })
    }
}
