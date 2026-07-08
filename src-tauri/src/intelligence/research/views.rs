use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CapabilityGraph {
    pub can_compile_rust: bool,
    pub can_compile_node: bool,
    pub can_create_commit: bool,
    pub can_read_filesystem: bool,
    pub can_write_filesystem: bool,
    pub can_access_network: bool,
    pub can_run_docker: bool,
}

impl CapabilityGraph {
    pub fn empty() -> Self {
        Self {
            can_compile_rust: false,
            can_compile_node: false,
            can_create_commit: false,
            can_read_filesystem: false,
            can_write_filesystem: false,
            can_access_network: false,
            can_run_docker: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ResourceGraph {
    pub cpu_cores: u32,
    pub memory_mb: u64,
    pub disk_mb: u64,
    pub active_workers: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanningView {
    pub mission_class: String,
    pub capabilities: CapabilityGraph,
    pub resources: ResourceGraph,
    pub root_modules: Vec<String>,
    pub dependencies: Vec<String>,
    pub entry_points: Vec<String>,
    pub hash: String,
}

impl PlanningView {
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
            mission_class: "unknown".to_string(),
            capabilities: CapabilityGraph::empty(),
            resources: ResourceGraph {
                cpu_cores: 0,
                memory_mb: 0,
                disk_mb: 0,
                active_workers: 0,
            },
            root_modules: vec![],
            dependencies: vec![],
            entry_points: vec![],
            hash: String::new(),
        }
    }
}

// In Phase 8.3+, a ProjectionRuntime would dynamically generate these views from a KnowledgeGraph.
