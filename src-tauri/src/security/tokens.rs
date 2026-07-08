use crate::kernel::deterministic::global_seed;
use crate::kernel::hash::CanonicalHash;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub id: String,
    pub issuer: String,
    pub subject: String,
    pub capabilities: Vec<String>,
    pub issued_at: u64,
    pub expires_at: Option<u64>,
    signature: String,
}

impl CapabilityToken {
    pub fn new(
        issuer: &str,
        subject: &str,
        capabilities: Vec<String>,
        expires_in_secs: Option<u64>,
    ) -> Self {
        let now = global_seed()
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let expires_at = expires_in_secs.map(|s| now + s);

        let mut token = Self {
            id: global_seed().generate_id("TOKEN"),
            issuer: issuer.to_string(),
            subject: subject.to_string(),
            capabilities,
            issued_at: now,
            expires_at,
            signature: String::new(),
        };

        token.signature = token.compute_signature();
        token
    }

    fn compute_signature(&self) -> String {
        // In a real system, this would use HMAC or Ed25519.
        // For AIYRA V1.0 Platform Kernel, we use StableHash to ensure determinism.
        let payload = format!(
            "{}:{}:{}:{:?}:{}:{:?}",
            self.id, self.issuer, self.subject, self.capabilities, self.issued_at, self.expires_at
        );
        payload.canonical_hash()
    }

    pub fn is_valid(&self) -> bool {
        let now = global_seed()
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        if let Some(exp) = self.expires_at {
            if now > exp {
                return false;
            }
        }
        self.signature == self.compute_signature()
    }

    pub fn has_capability(&self, cap: &str) -> bool {
        self.capabilities.iter().any(|c| c == cap || c == "*")
    }
}
