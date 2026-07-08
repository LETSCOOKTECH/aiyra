use crate::kernel::universal::RuntimeId;
use crate::kernel::KernelError;
use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CapabilityToken {
    pub id: [u8; 32], // 256-bit random ID
    pub version: u32,
    pub issuer: String,
    pub audience: String,
    pub scopes: Vec<String>,
    pub issued_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub nonce: u64,
    pub payload_hash: [u8; 32],
    #[serde(with = "signature_serde")]
    pub signature: Signature,
}

mod signature_serde {
    use ed25519_dalek::Signature;
    use serde::{self, Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(sig: &Signature, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_bytes(&sig.to_bytes())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<Signature, D::Error>
    where
        D: Deserializer<'de>,
    {
        let bytes: Vec<u8> = serde::Deserialize::deserialize(deserializer)?;
        let mut arr = [0u8; 64];
        if bytes.len() == 64 {
            arr.copy_from_slice(&bytes);
            Ok(Signature::from_bytes(&arr))
        } else {
            Err(serde::de::Error::custom("Invalid signature length"))
        }
    }
}

impl CapabilityToken {
    pub fn verify(&self, verifying_key: &VerifyingKey) -> Result<(), KernelError> {
        if Utc::now() > self.expires_at {
            return Err(KernelError::SecurityError(
                "Capability token expired".into(),
            ));
        }

        let mut hasher = Sha256::new();
        hasher.update(&self.id);
        hasher.update(&self.version.to_le_bytes());
        hasher.update(self.issuer.as_bytes());
        hasher.update(self.audience.as_bytes());
        for scope in &self.scopes {
            hasher.update(scope.as_bytes());
        }
        hasher.update(self.issued_at.timestamp().to_le_bytes());
        hasher.update(self.expires_at.timestamp().to_le_bytes());
        hasher.update(&self.nonce.to_le_bytes());
        let computed_hash = hasher.finalize();

        if computed_hash.as_slice() != self.payload_hash {
            return Err(KernelError::SecurityError(
                "Capability hash mismatch".into(),
            ));
        }

        verifying_key
            .verify(&self.payload_hash, &self.signature)
            .map_err(|_| KernelError::SecurityError("Capability signature invalid".into()))?;

        Ok(())
    }
}

pub struct CapabilityInitialization {
    capabilities: Arc<RwLock<HashMap<RuntimeId, CapabilityToken>>>,
    sealed: Arc<RwLock<bool>>,
    root_key: SigningKey,
}

impl CapabilityInitialization {
    pub fn new() -> Self {
        let mut csprng = OsRng;
        let root_key = SigningKey::generate(&mut csprng);

        Self {
            capabilities: Arc::new(RwLock::new(HashMap::new())),
            sealed: Arc::new(RwLock::new(false)),
            root_key,
        }
    }

    pub fn verifying_key(&self) -> VerifyingKey {
        self.root_key.verifying_key()
    }

    pub async fn generate_root_tokens(&self, runtimes: &[RuntimeId]) -> Result<(), KernelError> {
        let is_sealed = *self.sealed.read().await;
        if is_sealed {
            return Err(KernelError::SecurityError(
                "Cannot generate root tokens after capabilities are sealed".into(),
            ));
        }

        let mut lock = self.capabilities.write().await;
        for id in runtimes {
            use rand_core::RngCore;
            let mut csprng = OsRng;
            let mut token_id = [0u8; 32];
            csprng.fill_bytes(&mut token_id);
            let nonce = csprng.next_u64();

            let now = Utc::now();
            let expires = now + chrono::Duration::hours(24);

            let mut hasher = Sha256::new();
            hasher.update(&token_id);
            hasher.update(&1u32.to_le_bytes());
            hasher.update(b"aiyra_kernel");
            hasher.update(id.0.as_bytes());
            hasher.update(b"root"); // single scope
            hasher.update(now.timestamp().to_le_bytes());
            hasher.update(expires.timestamp().to_le_bytes());
            hasher.update(&nonce.to_le_bytes());

            let mut payload_hash = [0u8; 32];
            payload_hash.copy_from_slice(&hasher.finalize());

            let signature = self.root_key.sign(&payload_hash);

            lock.insert(
                id.clone(),
                CapabilityToken {
                    id: token_id,
                    version: 1,
                    issuer: "aiyra_kernel".to_string(),
                    audience: id.0.to_string(),
                    scopes: vec!["root".to_string()],
                    issued_at: now,
                    expires_at: expires,
                    nonce,
                    payload_hash,
                    signature,
                },
            );
        }
        Ok(())
    }

    pub async fn seal_capabilities(&self) -> Result<(), KernelError> {
        let mut sealed = self.sealed.write().await;
        *sealed = true;
        Ok(())
    }

    pub async fn get_capability(&self, id: &RuntimeId) -> Result<CapabilityToken, KernelError> {
        let lock = self.capabilities.read().await;
        lock.get(id).cloned().ok_or_else(|| {
            KernelError::SecurityError(format!("No capability token found for {:?}", id))
        })
    }
}

impl Default for CapabilityInitialization {
    fn default() -> Self {
        Self::new()
    }
}
