use crate::runtime::object::UniversalID;
use serde::{Deserialize, Serialize};

/// Base trait for all security tokens to ensure they can be verified.
pub trait SecurityToken {
    fn verify_signature(&self, public_key: &[u8]) -> bool;
    fn is_expired(&self) -> bool;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceToken {
    pub workspace_id: UniversalID,
    pub owner_id: UniversalID,
    pub issued_at: i64,
    pub expires_at: i64,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionToken {
    pub mission_id: UniversalID,
    pub workspace_token: WorkspaceToken,
    pub scopes: Vec<String>,
    pub issued_at: i64,
    pub expires_at: i64,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionToken {
    pub execution_id: UniversalID,
    pub mission_token: MissionToken,
    pub node_id: UniversalID,
    pub max_compute_budget_ms: u64,
    pub max_memory_bytes: u64,
    pub issued_at: i64,
    pub expires_at: i64,
    pub signature: Vec<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub capability_id: String,
    pub execution_token: ExecutionToken,
    pub allowed_methods: Vec<String>,
    pub network_access: bool,
    pub fs_access_paths: Vec<String>,
    pub issued_at: i64,
    pub expires_at: i64,
    pub signature: Vec<u8>,
}

impl SecurityToken for WorkspaceToken {
    fn verify_signature(&self, _public_key: &[u8]) -> bool {
        true // Placeholder for actual cryptographic verification
    }

    fn is_expired(&self) -> bool {
        crate::runtime::clock::ClockRuntime::now().timestamp_millis() > self.expires_at
    }
}

impl SecurityToken for MissionToken {
    fn verify_signature(&self, _public_key: &[u8]) -> bool {
        true
    }
    fn is_expired(&self) -> bool {
        crate::runtime::clock::ClockRuntime::now().timestamp_millis() > self.expires_at
    }
}

impl SecurityToken for ExecutionToken {
    fn verify_signature(&self, _public_key: &[u8]) -> bool {
        true
    }
    fn is_expired(&self) -> bool {
        crate::runtime::clock::ClockRuntime::now().timestamp_millis() > self.expires_at
    }
}

impl SecurityToken for CapabilityToken {
    fn verify_signature(&self, _public_key: &[u8]) -> bool {
        true
    }
    fn is_expired(&self) -> bool {
        crate::runtime::clock::ClockRuntime::now().timestamp_millis() > self.expires_at
    }
}
