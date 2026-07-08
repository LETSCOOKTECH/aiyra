// Core Foundations
pub mod capabilities;
pub mod context;
pub mod events;
pub mod evidence;
pub mod features;
pub mod graph;
pub mod hooks;
pub mod types;

// Deep Algorithmic Systems
pub mod boot_artifact;
pub mod budget_enforcer;
pub mod certificate_chain;
pub mod compatibility;
pub mod contract_validator;
pub mod dependency_cache;
pub mod dependency_verifier;
pub mod discovery;
pub mod integrity;
pub mod journal;
pub mod manifest;
pub mod optimizer;
pub mod planner;
pub mod policy;
pub mod readiness;
pub mod recorder;
pub mod recovery;
pub mod replay;
pub mod resource_allocator;
pub mod rollback;
pub mod scheduler;
pub mod telemetry;
pub mod timing;
pub mod transaction;
pub mod watchdog;

// Orchestration & Public API
pub mod orchestrator;
pub mod pipeline;

pub use context::BootContext;
pub use events::BootEvent;
pub use orchestrator::BootOrchestrator;
pub use pipeline::BootPipeline;
pub use types::{BootMode, BootReason};
