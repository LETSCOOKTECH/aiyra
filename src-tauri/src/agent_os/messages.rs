use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentMessage {
    pub id: String,
    pub parent_id: Option<String>,
    pub sender: String,
    pub receiver: String,
    pub mission_id: String,
    pub payload: String, // Typically JSON/bincode
    pub priority: u8,
    pub timestamp: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentManifest {
    pub id: String,
    pub version: String,
    pub description: String,
    pub required_permissions: Vec<String>,
    pub max_parallelism: u32,
    pub estimated_memory_mb: u32,
}
