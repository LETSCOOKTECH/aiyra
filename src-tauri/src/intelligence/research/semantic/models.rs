use crate::runtime::object::id::UniversalID;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// The Semantic Intermediate Representation (IR) entity types.
/// This representation is completely language-independent.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EntityType {
    Workspace,
    Package,
    Module,
    Namespace,
    Class,
    Struct,
    Trait,
    Interface,
    Enum,
    Function,
    Method,
    Variable,
    Field,
    Parameter,
    Constant,
    Macro,
    Attribute,
    Annotation,
    Import,
    Export,
    Dependency,
    Configuration,
    EntryPoint,
    Test,
    BuildTarget,
    Documentation,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Visibility {
    Public,
    Private,
    Protected,
    Internal,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SourceLocation {
    pub file_path: String,
    pub start_line: usize,
    pub start_col: usize,
    pub end_line: usize,
    pub end_col: usize,
}

impl SourceLocation {
    pub fn empty() -> Self {
        Self {
            file_path: String::new(),
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 0,
        }
    }
}

/// The core universal Semantic Entity object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SemanticEntity {
    pub id: UniversalID,
    pub name: String,
    pub entity_type: EntityType,
    pub version: u64,
    pub visibility: Visibility,
    pub location: SourceLocation,
    pub metadata: HashMap<String, serde_json::Value>,
    pub provenance_id: UniversalID,
    pub confidence: f32,
    pub hash: String,
}

impl SemanticEntity {
    pub fn compute_hash(&self) -> String {
        // Compute hash ignoring the hash field itself
        let mut clone = self.clone();
        clone.hash = String::new();
        crate::kernel::hash::CanonicalHash::canonical_hash(&clone)
    }

    pub fn update_hash(&mut self) {
        self.hash = self.compute_hash();
    }
}

/// The language-independent Semantic Relations
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SemanticRelation {
    Contains,
    Imports,
    Exports,
    Calls,
    Reads,
    Writes,
    Creates,
    Consumes,
    Produces,
    Implements,
    Inherits,
    DependsOn,
    References,
    Tests,
    Documents,
    Uses,
    Generates,
    Observes,
    Verifies,
}
