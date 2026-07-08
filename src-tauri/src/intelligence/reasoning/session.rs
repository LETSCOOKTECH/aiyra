use crate::runtime::object::id::{ObjectType, UniversalID};
use serde::{Deserialize, Serialize};

/// A point-in-time immutable snapshot of the Knowledge Graph for a reasoning session.
/// Guarantees that reasoning operates on a consistent dataset, ensuring deterministic replay.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeSnapshot {
    pub id: UniversalID,
    pub timestamp: u64,
    pub root_hash: String,
    // Typically this would hold the index state or be a read-only handle to the Graph.
    // For deterministic mock purposes, we represent it abstractly.
    pub is_frozen: bool,
}

impl KnowledgeSnapshot {
    pub fn new(id: UniversalID, timestamp: u64, root_hash: String) -> Self {
        Self {
            id,
            timestamp,
            root_hash,
            is_frozen: true,
        }
    }
}

/// The Reasoning Policy dictates how the reasoning engine should behave for a specific mission.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ReasoningPolicy {
    Fast,
    Balanced,
    Thorough,
    SafetyFirst,
    CostFirst,
    Research,
    Emergency,
}

/// The primary container owning all artifacts for a given mission's reasoning process.
/// This acts as the replay boundary.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReasoningSession {
    pub session_id: UniversalID,
    pub mission_id: UniversalID,
    pub policy: ReasoningPolicy,
    pub snapshot_id: UniversalID,
    pub start_timestamp: u64,
    pub completed: bool,

    // Tracking artifact IDs generated during the session.
    pub goal_analysis_id: Option<UniversalID>,
    pub facts_id: Option<UniversalID>,
    pub hypotheses_ids: Vec<UniversalID>,
    pub contradictions_ids: Vec<UniversalID>,
    pub alternatives_ids: Vec<UniversalID>,
    pub decision_matrix_id: Option<UniversalID>,
    pub confidence_id: Option<UniversalID>,
    pub abstract_strategy_id: Option<UniversalID>,
    pub reflection_id: Option<UniversalID>,
    pub explanation_id: Option<UniversalID>,
}

impl ReasoningSession {
    pub fn new(
        mission_id: UniversalID,
        snapshot_id: UniversalID,
        policy: ReasoningPolicy,
        timestamp: u64,
    ) -> Self {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        mission_id.hash(&mut hasher);
        snapshot_id.hash(&mut hasher);
        timestamp.hash(&mut hasher);
        let hash = hasher.finish();
        let session_id = UniversalID(format!("{}-DET-{:016X}", ObjectType::Artifact, hash));

        Self {
            session_id,
            mission_id,
            policy,
            snapshot_id,
            start_timestamp: timestamp,
            completed: false,
            goal_analysis_id: None,
            facts_id: None,
            hypotheses_ids: Vec::new(),
            contradictions_ids: Vec::new(),
            alternatives_ids: Vec::new(),
            decision_matrix_id: None,
            confidence_id: None,
            abstract_strategy_id: None,
            reflection_id: None,
            explanation_id: None,
        }
    }

    pub fn generate_id(&self, obj_type: ObjectType, context: &str) -> UniversalID {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        let mut hasher = DefaultHasher::new();
        self.session_id.hash(&mut hasher);
        self.start_timestamp.hash(&mut hasher);
        context.hash(&mut hasher);
        let hash = hasher.finish();
        UniversalID(format!("{}-DET-{:016X}", obj_type, hash))
    }
}
