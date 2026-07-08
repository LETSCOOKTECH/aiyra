use anyhow::{Context as AnyhowContext, Result};
use serde::Serialize;
use sha2::{Digest, Sha256};

/// Computes a canonical hash for any serializable object using Bincode + SHA256.
pub fn compute_canonical_hash<T: Serialize>(obj: &T) -> Result<String> {
    let bytes = bincode::serialize(obj).context("Failed to canonicalize context object")?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    let result = hasher.finalize();
    Ok(result.iter().map(|b| format!("{:02x}", b)).collect())
}

/// A structure to hold the hashes of individual sub-contexts, which are then
/// hashed together to form the Context Root Hash (Merkle tree approach).
#[derive(Debug, Clone, Serialize)]
pub struct ContextMerkleTree {
    pub mission_hash: String,
    pub workspace_hash: String,
    pub policy_hash: String,
    pub trust_hash: String,
    pub economics_hash: String,
    pub memory_hash: String,
    pub observation_hash: String,
    pub execution_hash: String,
    pub capability_hash: String,
    pub model_hash: String,
    pub knowledge_hash: String,
    pub user_hash: String,
    pub environment_hash: String,
}

impl ContextMerkleTree {
    pub fn compute_root_hash(&self) -> Result<String> {
        compute_canonical_hash(self)
    }
}

pub struct ContextHasher;

impl ContextHasher {
    /// Computes the Merkle root hash of this context by hashing all sub-contexts
    pub fn compute_root_hash(
        context: &crate::runtime::context::engine::UnifiedContext,
    ) -> Result<String> {
        let merkle_tree = ContextMerkleTree {
            mission_hash: compute_canonical_hash(&context.mission)?,
            workspace_hash: compute_canonical_hash(&context.workspace)?,
            policy_hash: compute_canonical_hash(&context.policy)?,
            trust_hash: compute_canonical_hash(&context.trust)?,
            economics_hash: compute_canonical_hash(&context.economics)?,
            memory_hash: compute_canonical_hash(&context.memory)?,
            observation_hash: compute_canonical_hash(&context.observation)?,
            execution_hash: compute_canonical_hash(&context.execution)?,
            capability_hash: compute_canonical_hash(&context.capability)?,
            model_hash: compute_canonical_hash(&context.model)?,
            knowledge_hash: compute_canonical_hash(&context.knowledge)?,
            user_hash: compute_canonical_hash(&context.user)?,
            environment_hash: compute_canonical_hash(&context.environment)?,
        };

        merkle_tree.compute_root_hash()
    }
}
