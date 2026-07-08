use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StateHash {
    pub kernel_hash: String,
    pub execution_hash: String,
    pub projection_hash: String,
    pub resource_hash: String,
    pub memory_hash: String,
    pub policy_hash: String,
    pub scheduler_hash: String,
    pub composite_hash: String,
}

impl StateHash {
    pub fn compute(
        kernel: &str,
        execution: &str,
        projection: &str,
        resource: &str,
        memory: &str,
        policy: &str,
        scheduler: &str,
    ) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(kernel.as_bytes());
        hasher.update(execution.as_bytes());
        hasher.update(projection.as_bytes());
        hasher.update(resource.as_bytes());
        hasher.update(memory.as_bytes());
        hasher.update(policy.as_bytes());
        hasher.update(scheduler.as_bytes());

        let result = hasher.finalize();
        let composite = result
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        Self {
            kernel_hash: kernel.to_string(),
            execution_hash: execution.to_string(),
            projection_hash: projection.to_string(),
            resource_hash: resource.to_string(),
            memory_hash: memory.to_string(),
            policy_hash: policy.to_string(),
            scheduler_hash: scheduler.to_string(),
            composite_hash: composite,
        }
    }

    pub fn empty() -> Self {
        Self::compute(
            "empty", "empty", "empty", "empty", "empty", "empty", "empty",
        )
    }
}
