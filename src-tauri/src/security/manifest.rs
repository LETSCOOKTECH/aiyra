use crate::kernel::hash::CanonicalHash;
use crate::security::trust::TrustLevel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeManifest {
    pub id: String,
    pub version: String,
    pub author: String,
    pub required_capabilities: Vec<String>,
    pub provided_capabilities: Vec<String>,
    pub trust_level: TrustLevel,
    pub hash: String,
}

impl RuntimeManifest {
    pub fn verify(&self) -> bool {
        // Compute structural hash without the hash field
        let structural = format!(
            "{}:{}:{}:{:?}:{:?}:{:?}",
            self.id,
            self.version,
            self.author,
            self.required_capabilities,
            self.provided_capabilities,
            self.trust_level
        );
        structural.canonical_hash() == self.hash
    }
}
