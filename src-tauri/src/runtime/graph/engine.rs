use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, RwLock};

use crate::runtime::graph::edge::GraphEdge;
use crate::runtime::graph::node::WorkNode;
use crate::runtime::object::UniversalID;

/// Represents a single mutation to the Work Graph topology.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GraphMutation {
    AddNode(WorkNode),
    UpdateNodeStatus(UniversalID, crate::runtime::graph::node::NodeStatus),
    RemoveNode(UniversalID),
    AddEdge {
        from: UniversalID,
        to: UniversalID,
        edge: GraphEdge,
    },
    RemoveEdge {
        from: UniversalID,
        to: UniversalID,
        edge: GraphEdge,
    },
}

#[derive(Debug, Clone)]
pub struct PropertyGraph {
    nodes: BTreeMap<UniversalID, WorkNode>,

    // Adjacency lists for out-edges and in-edges
    // Using BTreeMap/BTreeSet ensures deterministic iteration order.
    forward_edges: BTreeMap<UniversalID, BTreeMap<UniversalID, BTreeSet<GraphEdge>>>,
    backward_edges: BTreeMap<UniversalID, BTreeMap<UniversalID, BTreeSet<GraphEdge>>>,
}

impl Default for PropertyGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl PropertyGraph {
    pub fn new() -> Self {
        Self {
            nodes: BTreeMap::new(),
            forward_edges: BTreeMap::new(),
            backward_edges: BTreeMap::new(),
        }
    }

    pub fn apply_mutation(&mut self, mutation: GraphMutation) {
        match mutation {
            GraphMutation::AddNode(node) => {
                self.nodes.insert(node.id.clone(), node);
            }
            GraphMutation::UpdateNodeStatus(id, status) => {
                if let Some(node) = self.nodes.get_mut(&id) {
                    node.status = status;
                }
            }
            GraphMutation::RemoveNode(id) => {
                self.nodes.remove(&id);
                // We must carefully clean up edges if a node is deleted
                if let Some(out_edges) = self.forward_edges.remove(&id) {
                    for to_id in out_edges.keys() {
                        if let Some(in_edges) = self.backward_edges.get_mut(to_id) {
                            in_edges.remove(&id);
                        }
                    }
                }
                if let Some(in_edges) = self.backward_edges.remove(&id) {
                    for from_id in in_edges.keys() {
                        if let Some(out_edges) = self.forward_edges.get_mut(from_id) {
                            out_edges.remove(&id);
                        }
                    }
                }
            }
            GraphMutation::AddEdge { from, to, edge } => {
                self.forward_edges
                    .entry(from.clone())
                    .or_default()
                    .entry(to.clone())
                    .or_default()
                    .insert(edge.clone());

                self.backward_edges
                    .entry(to)
                    .or_default()
                    .entry(from)
                    .or_default()
                    .insert(edge);
            }
            GraphMutation::RemoveEdge { from, to, edge } => {
                if let Some(edges) = self.forward_edges.get_mut(&from) {
                    if let Some(target_edges) = edges.get_mut(&to) {
                        target_edges.remove(&edge);
                    }
                }
                if let Some(edges) = self.backward_edges.get_mut(&to) {
                    if let Some(source_edges) = edges.get_mut(&from) {
                        source_edges.remove(&edge);
                    }
                }
            }
        }
    }

    pub fn get_node(&self, id: &UniversalID) -> Option<&WorkNode> {
        self.nodes.get(id)
    }

    pub fn get_out_edges(
        &self,
        id: &UniversalID,
    ) -> Option<&BTreeMap<UniversalID, BTreeSet<GraphEdge>>> {
        self.forward_edges.get(id)
    }

    pub fn get_in_edges(
        &self,
        id: &UniversalID,
    ) -> Option<&BTreeMap<UniversalID, BTreeSet<GraphEdge>>> {
        self.backward_edges.get(id)
    }
}

pub struct GraphRuntime {
    graph: Arc<RwLock<PropertyGraph>>,
}

impl Default for GraphRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphRuntime {
    pub fn new() -> Self {
        Self {
            graph: Arc::new(RwLock::new(PropertyGraph::new())),
        }
    }

    /// Takes a verified mutation and applies it to the memory graph.
    /// In the full flow, this is called AFTER the Journal records the mutation.
    pub fn mutate(&self, mutation: GraphMutation) -> Result<(), anyhow::Error> {
        let mut graph = self
            .graph
            .write()
            .map_err(|_| anyhow::anyhow!("Graph lock poisoned"))?;
        graph.apply_mutation(mutation);
        Ok(())
    }

    /// Allows read-only access to the topological structure.
    pub fn read_graph<F, R>(&self, f: F) -> Result<R, anyhow::Error>
    where
        F: FnOnce(&PropertyGraph) -> R,
    {
        let graph = self
            .graph
            .read()
            .map_err(|_| anyhow::anyhow!("Graph lock poisoned"))?;
        Ok(f(&graph))
    }
}
