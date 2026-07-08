use crate::runtime::clock::ClockRuntime;
use serde::{Deserialize, Serialize};

use super::subcontexts::*;

/// UnifiedContext provides a consistent, immutable world-view for all AIYRA engines.
/// It uses a Git-like versioning system and Merkle-tree hashing for zero-genesis replays.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnifiedContext {
    pub header: ContextHeader,
    pub mission: MissionContext,
    pub workspace: WorkspaceContext,
    pub policy: PolicyContext,
    pub trust: TrustContext,
    pub economics: EconomicsContext,
    pub memory: MemoryContext,
    pub observation: ObservationContext,
    pub execution: ExecutionContext,
    pub capability: CapabilityContext,
    pub model: ModelContext,
    pub knowledge: KnowledgeContext,
    pub user: UserContext,
    pub environment: EnvironmentContext,
}

impl UnifiedContext {
    /// Creates the genesis context (V1)
    pub fn genesis() -> Self {
        Self {
            header: ContextHeader {
                id: crate::runtime::types::CorrelationId::new().to_string(), // Root context correlation
                version: 1,
                parent: None,
                root_hash: None,
                execution_seed: "0000000000000000000000000000000000000000000000000000000000000000"
                    .to_string(), // Placeholder, normally comes from Kernel
                mission_id: None,
                workspace_id: None,
                checkpoint_id: None,
                journal_cursor: None,
                build_version: "0.1.0".to_string(),
                schema_version: "1.0.0".to_string(),
                kernel_version: "1.0".to_string(),
                created_by_runtime: "aiyra.core.context".to_string(),
                timestamp: ClockRuntime::now().timestamp(),
            },
            mission: MissionContext::default(),
            workspace: WorkspaceContext::default(),
            policy: PolicyContext::default(),
            trust: TrustContext::default(),
            economics: EconomicsContext::default(),
            memory: MemoryContext::default(),
            observation: ObservationContext::default(),
            execution: ExecutionContext::default(),
            capability: CapabilityContext::default(),
            model: ModelContext::default(),
            knowledge: KnowledgeContext::default(),
            user: UserContext::default(),
            environment: EnvironmentContext::default(),
        }
    }

    /// Note: Hashing has been decoupled. Use `ContextHasher::compute_root_hash(&context)`
    /// explicitly (usually computed by calling `.compute_hash()` on the parent).
    pub fn evolve(&self, parent_hash: String) -> Self {
        let mut child = self.clone();
        child.header.id = crate::runtime::types::CorrelationId::new().to_string(); // New id for this version
        child.header.version += 1;
        child.header.timestamp = ClockRuntime::now().timestamp();
        child.header.parent = Some(parent_hash);
        // root_hash will be updated by the hasher
        child
    }
}
