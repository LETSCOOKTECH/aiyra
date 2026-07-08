use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMetadata {
    pub core: WorkspaceCore,
    pub stats: WorkspaceStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceCore {
    pub id: String,
    pub version: u32,
    pub created_at: DateTime<Utc>,
    pub status: WorkspaceStatus,
    pub schema_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceStats {
    pub total_tasks: u32,
    pub total_cost: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WorkspaceStatus {
    Active,
    Archived,
    Locked,
    Corrupted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceManifest {
    pub runtime_version: String,
    pub required_tools: Vec<String>,
    pub required_models: Vec<String>,
    pub minimum_aiyra: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceLock {
    pub pid: u32,
    pub session_id: String,
    pub started_at: DateTime<Utc>,
    pub last_heartbeat: DateTime<Utc>,
    pub engine_version: String,
}
