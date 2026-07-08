use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ObjectPayload {
    Mission(serde_json::Value),
    Goal(serde_json::Value),
    Task(serde_json::Value),
    Decision(serde_json::Value),
    Memory(serde_json::Value),
    Artifact(serde_json::Value),
    Research(serde_json::Value),
    Prompt(serde_json::Value),
    Model(serde_json::Value),
    Capability(serde_json::Value),
    Skill(serde_json::Value),
    Workflow(serde_json::Value),
    Policy(serde_json::Value),
    Verification(serde_json::Value),
    Evaluation(serde_json::Value),
    KnowledgeGraph(serde_json::Value),
    KnowledgeNode(serde_json::Value),
    KnowledgeEdge(serde_json::Value),
    Resource(serde_json::Value),
    Unknown(serde_json::Value),
}

// In the future, each of these variants will hold specific strongly typed structs
// like MissionPayload, TaskPayload, etc. For now, we use Value to allow the registry
// compilation while we build out the struct definitions in their respective UniversalRuntimes.
