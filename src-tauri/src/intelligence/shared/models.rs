use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MissionStatus {
    Created,
    IntentResolved,
    GoalUnderstood,
    ClarificationRequired,
    Researching,
    ResearchCompleted,
    Planning,
    PlanCreated,
    DecisionPending,
    DecisionApproved,
    DecisionRejected,
    EconomicsChecking,
    EconomicsApproved,
    EconomicsRejected,
    TrustChecking,
    TrustApproved,
    TrustRejected,
    CapabilityChecking,
    CapabilityApproved,
    CapabilityRejected,
    GraphBuilding,
    GraphBuilt,
    Executing,
    ExecutionCompleted,
    ExecutionFailed,
    Verifying,
    VerificationPassed,
    VerificationFailed,
    Repairing,
    ArtifactsGenerating,
    MemoryUpdating,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MissionState {
    pub mission_id: crate::runtime::object::UniversalID,
    pub status: MissionStatus,
    pub original_prompt: String,
}
