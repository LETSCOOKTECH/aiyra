use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkerResult {
    pub success: bool,
    pub outputs: Value,
    pub artifacts: Vec<String>,
    pub duration: Duration,
    pub stdout: String,
    pub stderr: String,
    pub metrics: Value,
    pub retryable: bool,
    pub diagnostics: String,
}

#[async_trait]
pub trait Worker: Send + Sync {
    async fn execute(&self, task_payload: Value) -> Result<WorkerResult, anyhow::Error>;
}

#[async_trait]
pub trait ProviderAdapter: Send + Sync {
    async fn invoke(&self, request: Value) -> Result<Value, anyhow::Error>;
}

#[async_trait]
pub trait KnowledgeProvider: Send + Sync {
    async fn query(&self, query_string: &str) -> Result<Vec<Value>, anyhow::Error>;
}
