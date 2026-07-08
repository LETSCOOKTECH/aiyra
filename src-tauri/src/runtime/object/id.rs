use serde::{Deserialize, Serialize};
use std::fmt;
use ulid::Ulid;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectType {
    Mission,
    Goal,
    Task,
    Decision,
    Memory,
    Artifact,
    Research,
    Prompt,
    Model,
    Capability,
    Skill,
    Workflow,
    Policy,
    Verification,
    Evaluation,
    KnowledgeGraph,
    KnowledgeNode,
    KnowledgeEdge,
    Resource,
    Unknown,
}

impl fmt::Display for ObjectType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            ObjectType::Mission => "MISSION",
            ObjectType::Goal => "GOAL",
            ObjectType::Task => "TASK",
            ObjectType::Decision => "DECISION",
            ObjectType::Memory => "MEMORY",
            ObjectType::Artifact => "ARTIFACT",
            ObjectType::Research => "RESEARCH",
            ObjectType::Prompt => "PROMPT",
            ObjectType::Model => "MODEL",
            ObjectType::Capability => "CAPABILITY",
            ObjectType::Skill => "SKILL",
            ObjectType::Workflow => "WORKFLOW",
            ObjectType::Policy => "POLICY",
            ObjectType::Verification => "VERIFICATION",
            ObjectType::Evaluation => "EVALUATION",
            ObjectType::KnowledgeGraph => "KNOWLEDGE_GRAPH",
            ObjectType::KnowledgeNode => "KNOWLEDGE_NODE",
            ObjectType::KnowledgeEdge => "KNOWLEDGE_EDGE",
            ObjectType::Resource => "RESOURCE",
            ObjectType::Unknown => "UNKNOWN",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct UniversalID(pub String);

impl UniversalID {
    pub fn new(obj_type: ObjectType) -> Self {
        let ulid = Ulid::new();
        // e.g., MISSION-2026-01H9B2...
        // We can just use the ULID string which contains timestamp data inherently.
        Self(format!("{}-{}", obj_type, ulid.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for UniversalID {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
