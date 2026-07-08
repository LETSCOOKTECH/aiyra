use crate::runtime::object::ObjectHandle;
use serde::{Deserialize, Serialize};

/// Empty trait/structs for Object types just to demonstrate `ObjectHandle<T>`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MissionPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspacePayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PolicyPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EconomicsPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObservationPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExecutionPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CapabilityPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KnowledgePayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserPayload;
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnvironmentPayload;

// Subcontexts hold collections of handles, not raw objects.

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ContextHeader {
    pub id: String,
    pub version: u64,
    pub parent: Option<String>,
    pub root_hash: Option<String>,
    pub execution_seed: String,
    pub mission_id: Option<String>,
    pub workspace_id: Option<String>,
    pub checkpoint_id: Option<String>,
    pub journal_cursor: Option<String>,
    pub build_version: String,
    pub schema_version: String,
    pub kernel_version: String,
    pub created_by_runtime: String,
    pub timestamp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MissionContext {
    pub active_missions: Vec<ObjectHandle<MissionPayload>>,
    pub current_mission: Option<ObjectHandle<MissionPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct WorkspaceContext {
    pub active_workspaces: Vec<ObjectHandle<WorkspacePayload>>,
    pub current_workspace: Option<ObjectHandle<WorkspacePayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PolicyContext {
    pub active_policies: Vec<ObjectHandle<PolicyPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TrustContext {
    pub trusted_entities: Vec<ObjectHandle<TrustPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EconomicsContext {
    pub active_budgets: Vec<ObjectHandle<EconomicsPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryContext {
    pub recent_memories: Vec<ObjectHandle<MemoryPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ObservationContext {
    pub recent_observations: Vec<ObjectHandle<ObservationPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExecutionContextIdentity {
    pub execution_id: String,
    pub system_id: String,
    pub workspace_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ExecutionContext {
    pub active_executions: Vec<ObjectHandle<ExecutionPayload>>,
    // Backward compatibility for old orchestrator/action code
    pub identity: ExecutionContextIdentity,
}

impl ExecutionContext {
    pub fn new(system_id: &str, workspace_id: &str) -> Self {
        Self {
            active_executions: vec![],
            identity: ExecutionContextIdentity {
                execution_id: crate::runtime::types::ExecutionId::new().to_string(),
                system_id: system_id.to_string(),
                workspace_id: workspace_id.to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CapabilityContext {
    pub active_capabilities: Vec<ObjectHandle<CapabilityPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelContext {
    pub active_models: Vec<ObjectHandle<ModelPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct KnowledgeContext {
    pub knowledge_graphs: Vec<ObjectHandle<KnowledgePayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UserContext {
    pub current_user: Option<ObjectHandle<UserPayload>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnvironmentContext {
    pub active_environments: Vec<ObjectHandle<EnvironmentPayload>>,
}
