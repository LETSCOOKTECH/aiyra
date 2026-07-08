use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CertificationLevel {
    L0Prototype = 0,
    L1ArchitecturallyCorrect = 1,
    L2BehaviorallyCorrect = 2,
    L3ProductionReady = 3,
    L4Certified = 4,
    L5MissionCritical = 5,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct CertificationScorecard {
    pub architecture: bool,
    pub lifecycle: bool,
    pub state_machine: bool,
    pub determinism: bool,
    pub replay: bool,
    pub recovery: bool,
    pub performance: bool,
    pub memory: bool,
    pub concurrency: bool,
    pub security: bool,
    pub level: CertificationLevel,
}

impl CertificationScorecard {
    pub fn empty() -> Self {
        Self {
            architecture: false,
            lifecycle: false,
            state_machine: false,
            determinism: false,
            replay: false,
            recovery: false,
            performance: false,
            memory: false,
            concurrency: false,
            security: false,
            level: CertificationLevel::L0Prototype,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum BuildMode {
    Debug,
    Development,
    Certification,
    Benchmark,
    Production,
    Replay,
    Recovery,
    Simulation, // Added per Phase 9 Freeze
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Stability {
    Experimental,
    Stable,
    Deprecated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum DependencyLevel {
    Required,
    Optional,
    Lazy,
    Conditional,
    DevelopmentOnly,
    CertificationOnly,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeDependency {
    pub id: String,
    pub level: DependencyLevel,
    pub version_req: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FailureCategory {
    Programmer(String), // e.g. Logic, Panic
    Configuration(String),
    Policy(String),         // e.g. Permission, Budget
    Resource(String),       // e.g. CPU, RAM, GPU, Browser
    Infrastructure(String), // e.g. Database, Journal, Storage, Disk
    Network(String),        // e.g. Timeout, DNS, TLS
    Model(String),          // e.g. Timeout, Hallucination, RateLimit
    Execution(String),      // e.g. Dependency, Deadlock
    Storage(String),
    Recovery(String),
    Fatal(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeContract {
    pub name: String,
    pub version: String,
    pub owner: String,
    pub domain: String,
    pub description: String,
    pub scorecard: CertificationScorecard,
    pub stability: Stability,

    // API & Data Versioning
    pub command_version: String,
    pub event_version: String,
    pub query_version: String,
    pub api_version: String,
    pub abi_version: String,
    pub state_version: String,
    pub schema_version: String,

    // Capabilities
    pub capabilities: Vec<String>,

    // Messaging
    pub commands: Vec<String>,
    pub events_published: Vec<String>,
    pub events_consumed: Vec<String>,
    pub queries: Vec<String>,

    // Projections
    pub read_models: Vec<String>,

    // Dependency Graph
    pub dependencies: Vec<RuntimeDependency>,
    pub forbidden_dependencies: Vec<String>,

    // Infrastructure Needs
    pub resources_required: Vec<String>,
    pub policies_required: Vec<String>,

    // Operational
    pub metrics: Vec<String>,
    pub health_checks: Vec<String>,

    // Recovery
    pub recovery_strategy: String,
    pub failure_modes: Vec<FailureCategory>,

    // Lifecycle & Compatibility
    pub feature_flags: Vec<String>,
    pub migration_version: u32,
    pub build_modes: Vec<BuildMode>,
    pub compatibility_matrix: Vec<String>,
    pub security_classification: String,
}

impl RuntimeContract {
    pub fn empty(name: &str) -> Self {
        Self {
            name: name.to_string(),
            version: "1.0.0".to_string(),
            owner: "aiyra".to_string(),
            domain: "core".to_string(),
            description: "Default runtime".to_string(),
            scorecard: CertificationScorecard::empty(),
            stability: Stability::Experimental,

            command_version: "v1".to_string(),
            event_version: "v1".to_string(),
            query_version: "v1".to_string(),
            api_version: "v1".to_string(),
            abi_version: "v1".to_string(),
            state_version: "v1".to_string(),
            schema_version: "v1".to_string(),

            capabilities: vec![],

            commands: vec![],
            events_published: vec![],
            events_consumed: vec![],
            queries: vec![],

            read_models: vec![],

            dependencies: vec![],
            forbidden_dependencies: vec![],

            resources_required: vec![],
            policies_required: vec![],

            metrics: vec![],
            health_checks: vec![],

            recovery_strategy: "restart".to_string(),
            failure_modes: vec![],

            feature_flags: vec![],
            migration_version: 1,
            build_modes: vec![BuildMode::Development],
            compatibility_matrix: vec![],
            security_classification: "internal".to_string(),
        }
    }
}
