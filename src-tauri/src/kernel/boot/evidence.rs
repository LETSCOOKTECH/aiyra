use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootEvidence {
    pub timestamp: DateTime<Utc>,
    pub step: String,
    pub data_hash: String,
    pub signature: String, // Ed25519 signature hex
}

impl BootEvidence {
    pub fn new(step: &str, data_hash: &str, signature: &str) -> Self {
        Self {
            timestamp: Utc::now(),
            step: step.to_string(),
            data_hash: data_hash.to_string(),
            signature: signature.to_string(),
        }
    }
}
