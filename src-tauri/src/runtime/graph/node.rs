use crate::runtime::object::UniversalID;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeType {
    Mission,
    Goal,
    Project,
    Milestone,
    Research,
    Requirement,
    Constraint,
    Risk,
    Decision,
    Alternative,
    Task,
    Artifact,
    Memory,
    Observation,
    Verification,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum NodeStatus {
    Pending,
    InProgress,
    Completed,
    Failed,
    Blocked,
    Skipped,
    Archived,
}

/// A WorkNode represents a UniversalObject vertex in the Universal Work Graph.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct WorkNode {
    pub id: UniversalID,
    pub node_type: NodeType,
    pub status: NodeStatus,
    pub label: String, // Short summary
    pub created_at: i64,
}

impl WorkNode {
    pub fn new(id: UniversalID, node_type: NodeType, label: &str) -> Self {
        Self {
            id,
            node_type,
            status: NodeStatus::Pending,
            label: label.to_string(),
            created_at: crate::runtime::clock::ClockRuntime::now().timestamp_millis(),
        }
    }
}
