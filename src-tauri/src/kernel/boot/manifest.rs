use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IsolationLevel {
    Process,
    Thread,
    Sandbox,
    Kernel,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum SecurityClassification {
    Public,
    Internal,
    Confidential,
    Restricted,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum RestartPolicy {
    Always,
    OnFailure,
    Never,
    ExponentialBackoff,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceBudget {
    pub cpu_cores: f32,
    pub memory_mb: u64,
    pub threads: u32,
    pub file_descriptors: u32,
    pub sockets: u32,
    pub startup_timeout_ms: u64,
    pub ipc_channels: u32,
    pub storage_mb: u64,
}

impl Default for ResourceBudget {
    fn default() -> Self {
        Self {
            cpu_cores: 0.5,
            memory_mb: 128,
            threads: 4,
            file_descriptors: 64,
            sockets: 16,
            startup_timeout_ms: 5000,
            ipc_channels: 16,
            storage_mb: 256,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareRequirements {
    pub os: Vec<String>,
    pub cpu_features: Vec<String>,
    pub gpu_features: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootManifest {
    pub runtime_id: String,
    pub version: String,
    pub abi_version: String,
    pub protocol_version: String,
    pub schema_version: String,
    pub hash: String,
    pub signature: String,
    pub owner: String,

    pub dependencies: Vec<String>,
    pub optional_dependencies: Vec<String>,

    pub boot_priority: i32,
    pub restart_policy: RestartPolicy,

    pub required_capabilities: Vec<String>,
    pub provided_capabilities: Vec<String>,

    pub health_checks: Vec<String>,
    pub migration_version: u32,

    pub compatibility_flags: Vec<String>,
    pub feature_flags: Vec<String>,

    pub resource_budget: ResourceBudget,
    pub security_classification: SecurityClassification,
    pub isolation_level: IsolationLevel,

    pub hardware_requirements: HardwareRequirements,
}
