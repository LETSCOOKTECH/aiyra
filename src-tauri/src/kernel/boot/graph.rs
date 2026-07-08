use crate::kernel::universal::RuntimeId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootGraph {
    pub nodes: HashMap<RuntimeId, BootNode>,
    pub edges: Vec<(RuntimeId, RuntimeId)>, // from -> to (dependency)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootNode {
    pub id: RuntimeId,
    pub component_type: String,
    pub critical_path: bool,
}

impl BootGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            edges: Vec::new(),
        }
    }

    pub fn add_node(&mut self, node: BootNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn add_edge(&mut self, from: RuntimeId, to: RuntimeId) {
        self.edges.push((from, to));
    }
}

impl Default for BootGraph {
    fn default() -> Self {
        Self::new()
    }
}
