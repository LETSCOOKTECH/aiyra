use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

use super::id::UniversalID;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ObjectVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub generation: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum LifecycleState {
    Created,
    Pending,
    Running,
    Completed,
    Waiting,
    Blocked,
    Cancelled,
    Archived,
    Deleted,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LifecycleEvent {
    pub state: LifecycleState,
    pub timestamp: u64,
    pub modified_by_runtime: String,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PermissionPolicy {
    pub read: HashSet<String>, // Runtimes or user IDs
    pub write: HashSet<String>,
    pub execute: HashSet<String>,
    pub delete: HashSet<String>,
    pub share: HashSet<String>,
    pub export: HashSet<String>,
    pub owner: String, // Primary owner identity
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Reference {
    pub id: UniversalID,
    pub relationship: String, // e.g., "DependsOn", "CreatedBy"
    pub strength: u8,         // e.g., 0-100 to dictate strictness
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectSchema {
    pub schema_version: String,
    pub serialization: String,     // e.g., "json", "bincode"
    pub migration: Option<String>, // Path or ref to migration strategy
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectMetadata {
    pub id: UniversalID,
    pub version: ObjectVersion,
    pub created_at: u64,
    pub updated_at: u64,

    // Provenance
    pub owner_runtime: String,
    pub created_by_runtime: String,
    pub modified_by_runtime: String,

    // Security & Structure
    pub permissions: PermissionPolicy,
    pub schema: ObjectSchema,

    // Lifecycle
    pub current_state: LifecycleState,
    pub history: Vec<LifecycleEvent>,

    // Graph Integrity
    pub references: Vec<Reference>,

    // Lookups
    pub tags: HashSet<String>,
    pub labels: HashMap<String, String>,

    // Integrity
    pub hash: String, // SHA256(Metadata + Payload)
}

impl ObjectMetadata {
    pub fn new(id: UniversalID, runtime: &str) -> Self {
        Self {
            id,
            version: ObjectVersion {
                major: 1,
                minor: 0,
                patch: 0,
                generation: 1,
            },
            created_at: 0,
            updated_at: 0,
            owner_runtime: runtime.to_string(),
            created_by_runtime: runtime.to_string(),
            modified_by_runtime: runtime.to_string(),
            permissions: PermissionPolicy {
                read: HashSet::new(),
                write: HashSet::new(),
                execute: HashSet::new(),
                delete: HashSet::new(),
                share: HashSet::new(),
                export: HashSet::new(),
                owner: runtime.to_string(),
            },
            schema: ObjectSchema {
                schema_version: "1.0".to_string(),
                serialization: "json".to_string(),
                migration: None,
            },
            current_state: LifecycleState::Created,
            history: Vec::new(),
            references: Vec::new(),
            tags: HashSet::new(),
            labels: HashMap::new(),
            hash: String::new(),
        }
    }
}
