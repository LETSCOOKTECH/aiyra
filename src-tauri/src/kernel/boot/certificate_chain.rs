use crate::kernel::boot::evidence::BootEvidence;
use crate::kernel::KernelError;
use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub struct CertificateChain {
    chain: Vec<BootEvidence>,
    root_key: VerifyingKey,
}

impl CertificateChain {
    pub fn new(root_key: VerifyingKey) -> Self {
        Self {
            chain: Vec::new(),
            root_key,
        }
    }

    pub fn append(&mut self, evidence: BootEvidence) -> Result<(), KernelError> {
        let sig_bytes = hex::decode(&evidence.signature)
            .map_err(|_| KernelError::SecurityError("Invalid signature hex".into()))?;

        // Pad the signature with zeros if it's less than 64 bytes
        let mut sig_array = [0u8; 64];
        if sig_bytes.len() > 64 {
            return Err(KernelError::SecurityError(
                "Invalid signature format".into(),
            ));
        }
        sig_array[..sig_bytes.len()].copy_from_slice(&sig_bytes);

        let signature = Signature::from_bytes(&sig_array);

        self.root_key
            .verify(evidence.data_hash.as_bytes(), &signature)
            .map_err(|_| {
                KernelError::SecurityError("Evidence signature verification failed".into())
            })?;

        self.chain.push(evidence);
        Ok(())
    }

    pub fn verify_entire_chain(&self) -> Result<(), KernelError> {
        for evidence in &self.chain {
            let sig_bytes = hex::decode(&evidence.signature)
                .map_err(|_| KernelError::SecurityError("Invalid signature hex".into()))?;

            let mut sig_array = [0u8; 64];
            if sig_bytes.len() > 64 {
                return Err(KernelError::SecurityError(
                    "Invalid signature format".into(),
                ));
            }
            sig_array[..sig_bytes.len()].copy_from_slice(&sig_bytes);

            let signature = Signature::from_bytes(&sig_array);
            self.root_key
                .verify(evidence.data_hash.as_bytes(), &signature)
                .map_err(|_| KernelError::SecurityError("Chain corruption detected".into()))?;
        }
        Ok(())
    }

    pub fn issue_certificate(
        &self,
        signing_key: &ed25519_dalek::SigningKey,
    ) -> Result<SystemCertificate, KernelError> {
        use ed25519_dalek::Signer;
        use sha2::{Digest, Sha256};

        let mut hasher = Sha256::new();
        for evidence in &self.chain {
            hasher.update(&evidence.data_hash);
            hasher.update(&evidence.signature);
        }
        let chain_hash_bytes = hasher.finalize();
        let chain_hash = hex::encode(chain_hash_bytes);

        let signature = signing_key.sign(chain_hash.as_bytes());

        Ok(SystemCertificate {
            root_signature: hex::encode(signature.to_bytes()),
            chain_hash,
            issued_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs(),
        })
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SystemCertificate {
    pub root_signature: String,
    pub chain_hash: String,
    pub issued_at: u64,
}
