use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum Relationship {
    // Execution flow
    DependsOn,
    Blocks,
    Supersedes,

    // Ownership and Composition
    OwnedBy,
    RelatedTo,
    References,

    // Input / Output
    Uses,
    Creates,
    Consumes,
    Requires,
    DerivedFrom,
    GeneratedBy,

    // Decisions & Approvals
    Approves,
    Rejects,
    VerifiedBy,

    // Knowledge & Learning
    LearnsFrom,
    Improves,

    // Orchestration
    ScheduledBy,
    ExecutedBy,
    CommunicatesWith,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphEdge {
    pub relationship: Relationship,
    pub created_at: i64,
}

impl GraphEdge {
    pub fn new(relationship: Relationship) -> Self {
        Self {
            relationship,
            created_at: crate::runtime::clock::ClockRuntime::now().timestamp_millis(),
        }
    }
}
