use crate::runtime::object::UniversalID;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    pub source: String,
    pub provider: String,
    pub collected_at: u64,
    pub workspace_id: String,
    pub mission_id: String,
    pub execution_id: String,
    pub journal_sequence: u64,
    pub journal_event_id: String,
    pub object_version: String,
    pub execution_seed: String,
    pub logical_clock: u64,
}

impl Provenance {
    pub fn empty() -> Self {
        Self {
            source: "".to_string(),
            provider: "".to_string(),
            collected_at: 0,
            workspace_id: "".to_string(),
            mission_id: "".to_string(),
            execution_id: "".to_string(),
            journal_sequence: 0,
            journal_event_id: "".to_string(),
            object_version: "".to_string(),
            execution_seed: "".to_string(),
            logical_clock: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Uncertainty {
    pub confidence: f32, // 0.0 to 1.0
    pub evidence: Vec<String>,
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeNode {
    pub id: UniversalID,
    pub node_type: String, // "Package", "Module", "Function", "File"
    pub properties: serde_json::Value,
    pub provenance: Provenance,
    pub uncertainty: Uncertainty,
    pub hash: String,
}

impl KnowledgeNode {
    pub fn compute_hash(&self) -> String {
        let mut clone = self.clone();
        clone.hash = String::new();
        crate::kernel::hash::CanonicalHash::canonical_hash(&clone)
    }
    pub fn update_hash(&mut self) {
        self.hash = self.compute_hash();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum RelationType {
    Contains,
    ContainedBy,
    DependsOn,
    DependencyOf,
    Imports,
    ImportedBy,
    Calls,
    CalledBy,
    Creates,
    CreatedBy,
    Reads,
    ReadBy,
    Writes,
    WrittenBy,
    Uses,
    UsedBy,
    Implements,
    ImplementedBy,
    Extends,
    ExtendedBy,
    Schedules,
    ScheduledBy,
    Verifies,
    VerifiedBy,
    Owns,
    OwnedBy,
    References,
    ReferencedBy,
    CommunicatesWith,
    LearnsFrom,
    Custom(String),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeEdge {
    pub id: UniversalID,
    pub source: UniversalID,
    pub target: UniversalID,
    pub relation: RelationType,
    pub properties: serde_json::Value,
    pub provenance: Provenance,
    pub hash: String,
}

impl KnowledgeEdge {
    pub fn compute_hash(&self) -> String {
        let mut clone = self.clone();
        clone.hash = String::new();
        crate::kernel::hash::CanonicalHash::canonical_hash(&clone)
    }
    pub fn update_hash(&mut self) {
        self.hash = self.compute_hash();
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeGraphMetadata {
    pub version: String,
    pub description: String,
    pub created_at: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum GraphDiff {
    NodeAdded(UniversalID),
    NodeRemoved(UniversalID),
    EdgeAdded(UniversalID),
    EdgeRemoved(UniversalID),
    PropertyUpdated {
        entity_id: UniversalID,
        key: String,
        new_value: serde_json::Value,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeGraph {
    pub graph_version: String,
    pub parent_graph_id: Option<UniversalID>,
    pub generation: u64,
    pub metadata: KnowledgeGraphMetadata,

    pub root_nodes: Vec<UniversalID>,
    pub object_references: HashMap<UniversalID, String>, // UniversalID -> ObjectType
    pub edge_index: HashMap<UniversalID, Vec<UniversalID>>, // source node -> edge IDs
    pub diffs_from_parent: Vec<GraphDiff>,

    // Basic cached metrics for simple debugging, not authoritative source
    pub statistics: HashMap<String, u64>,
    pub hash: String,
}

impl KnowledgeGraph {
    pub fn compute_hash(&self) -> String {
        let mut clone = self.clone();
        clone.hash = String::new();
        crate::kernel::hash::CanonicalHash::canonical_hash(&clone)
    }
    pub fn update_hash(&mut self) {
        self.hash = self.compute_hash();
    }
    pub fn empty() -> Self {
        Self {
            graph_version: "1.0".to_string(),
            parent_graph_id: None,
            generation: 1,
            metadata: KnowledgeGraphMetadata {
                version: "1.0".to_string(),
                description: "Empty Graph".to_string(),
                created_at: 0,
            },
            root_nodes: vec![],
            object_references: HashMap::new(),
            edge_index: HashMap::new(),
            diffs_from_parent: vec![],
            statistics: HashMap::new(),
            hash: String::new(),
        }
    }
}
