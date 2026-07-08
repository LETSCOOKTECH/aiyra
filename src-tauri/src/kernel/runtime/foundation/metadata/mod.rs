use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Semantic Version with strict parsing potential.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SemanticVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
    pub prerelease: Option<String>,
    pub build: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum VersionConstraint {
    Exact(SemanticVersion),
    GreaterThanOrEqual(SemanticVersion),
    LessThanOrEqual(SemanticVersion),
    Caret(SemanticVersion),
    Tilde(SemanticVersion),
}

/// The specific behavior class of the runtime.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RuntimeClass {
    Service,
    Daemon,
    Worker,
    Interactive,
    Background,
    Transient,
}

/// The mutable/versioned Descriptor.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeDescriptor {
    pub metadata: RuntimeMetadata,
    pub manifest: RuntimeManifest,
    pub version: SemanticVersion,
    pub abi_version: SemanticVersion,
    pub configuration: ConfigurationSchema,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeMetadata {
    pub name: String,
    pub author: String,
    pub description: Option<String>,
    pub signature: Option<String>,
    pub build_hash: String,
    pub build_timestamp: u64,
}

/// The Canonical Runtime Manifest.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RuntimeManifest {
    pub runtime_class: RuntimeClass,
    pub api_version: SemanticVersion,
    pub min_kernel_version: SemanticVersion,
    pub max_kernel_version: Option<SemanticVersion>,
    pub platform_support: Vec<String>,
    pub os_support: Vec<String>,
    pub architecture: Vec<String>,
    
    pub capabilities: CapabilityDeclarations,
    pub dependencies: DependencyDeclarations,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CapabilityPermission {
    Read,
    Write,
    Execute,
    Admin,
    AssumeRole,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CapabilityDescriptor {
    pub uri: String,
    pub version: SemanticVersion,
    pub permission: CapabilityPermission,
    pub required: bool,
    pub optional: bool,
    pub category: String,
    pub capability_kind: String,
    pub execution_mode: String,
    pub trust_level: String,
    pub isolation_requirement: String,
    pub resource_requirements: HashMap<String, String>,
    pub feature_flags: Vec<String>,
    pub experimental: bool,
    pub dependencies: Vec<String>,
    pub provider: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CapabilityDeclarations {
    pub declared: Vec<CapabilityDescriptor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DependencyDeclarations {
    pub required: HashMap<String, VersionConstraint>,
    pub optional: HashMap<String, VersionConstraint>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfigurationSchema {
    pub schema: HashMap<String, SchemaField>,
    pub migration_rules: Option<String>,
    pub validation_hooks: Vec<String>,
    pub default_generator: Option<String>,
    pub supports_dynamic_reload: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SchemaField {
    pub field_type: String,
    pub required: bool,
    pub default_value: Option<String>,
    pub allow_environment_override: bool,
    pub allow_cli_override: bool,
    pub deprecated: bool,
    pub experimental: bool,
    // Validation bounds
    pub min_range: Option<f64>,
    pub max_range: Option<f64>,
    pub allowed_enums: Option<Vec<String>>,
    pub regex_pattern: Option<String>,
    pub is_secret: bool,
}

impl RuntimeDescriptor {
    pub fn validate(&self) -> Result<(), String> {
        // More robust validation logic will live here
        Ok(())
    }
}
