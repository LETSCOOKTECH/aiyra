use serde::{Deserialize, Serialize};

/// The immutable identity of a Runtime.
/// This defines exactly *who* the runtime is and *who* spawned it.
/// It never changes during the lifecycle of the runtime.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct RuntimeIdentity {
    /// The unique identifier for this class of runtime (e.g., 'com.aiyra.agents.research').
    pub runtime_id: String,
    
    /// The unique identifier for this specific instance (e.g., UUID).
    pub instance_id: String,
    
    /// The identifier of the owner who instantiated this runtime.
    pub owner_id: String,
    
    /// The exact timestamp (Unix epoch in milliseconds) this identity was minted.
    pub creation_timestamp: u64,
}

impl RuntimeIdentity {
    pub fn new(runtime_id: String, instance_id: String, owner_id: String, creation_timestamp: u64) -> Self {
        Self {
            runtime_id,
            instance_id,
            owner_id,
            creation_timestamp,
        }
    }
}
