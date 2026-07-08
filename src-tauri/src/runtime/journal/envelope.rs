use crate::runtime::object::UniversalID;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub sequence_number: u64,
    pub previous_hash: String,
    pub event_hash: String,
    pub payload_hash: String,
    pub timestamp: i64,
    pub execution_seed: String,
    pub correlation_id: String,
    pub causation_id: String,
    pub event_type: String,
    pub workspace_id: UniversalID,
    pub mission_id: UniversalID,
    pub signature: Option<String>, // Signature is at the segment level generally, but structurally reserved
}

impl EventEnvelope {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        sequence_number: u64,
        previous_hash: String,
        payload_hash: String,
        timestamp: i64,
        execution_seed: String,
        correlation_id: String,
        causation_id: String,
        event_type: String,
        workspace_id: UniversalID,
        mission_id: UniversalID,
    ) -> Self {
        let mut envelope = Self {
            sequence_number,
            previous_hash,
            event_hash: String::new(),
            payload_hash,
            timestamp,
            execution_seed,
            correlation_id,
            causation_id,
            event_type,
            workspace_id,
            mission_id,
            signature: None,
        };
        envelope.event_hash = envelope.compute_hash();
        envelope
    }

    pub fn compute_hash(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut hasher = Sha256::new();
        hasher.update(self.sequence_number.to_be_bytes());
        hasher.update(self.previous_hash.as_bytes());
        hasher.update(self.payload_hash.as_bytes());
        hasher.update(self.timestamp.to_be_bytes());
        hasher.update(self.execution_seed.as_bytes());
        hasher.update(self.correlation_id.as_bytes());
        hasher.update(self.causation_id.as_bytes());
        hasher.update(self.event_type.as_bytes());
        hasher.update(self.workspace_id.0.as_bytes());
        hasher.update(self.mission_id.0.as_bytes());
        let result = hasher.finalize();
        result.iter().map(|b| format!("{:02x}", b)).collect()
    }
}
