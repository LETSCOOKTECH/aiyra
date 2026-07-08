use crate::runtime::graph::edge::Relationship;
use crate::runtime::graph::engine::PropertyGraph;
use crate::runtime::graph::node::WorkNode;
use crate::runtime::object::UniversalID;
use std::collections::{BTreeMap, BTreeSet};

/// An extracted, guaranteed acyclic DAG representing an executable plan.
#[derive(Debug, Clone)]
pub struct ExecutionDag {
    pub root_id: UniversalID,
    pub nodes: BTreeMap<UniversalID, WorkNode>,
    // Only stores dependency edges (A depends on B means B must execute before A).
    // Represented as `dependencies[A]` = set of things A depends on.
    pub dependencies: BTreeMap<UniversalID, BTreeSet<UniversalID>>,
}

impl ExecutionDag {
    /// Returns the nodes that have no unresolved dependencies.
    pub fn get_ready_nodes(&self) -> Vec<UniversalID> {
        let mut ready = Vec::new();
        for (id, deps) in &self.dependencies {
            if deps.is_empty() {
                ready.push(id.clone());
            }
        }
        ready
    }

    /// Marks a node as completed, removing it from all dependency lists.
    pub fn resolve_node(&mut self, completed_id: &UniversalID) {
        for deps in self.dependencies.values_mut() {
            deps.remove(completed_id);
        }
        self.dependencies.remove(completed_id);
    }
}

pub struct DagExtractor;

impl DagExtractor {
    /// Extracts an acyclic ExecutionDag starting from a specific target node (e.g., a Task or Goal).
    /// It traverses `DependsOn` edges backwards to find all prerequisites.
    /// Cycle detection prevents infinite loops.
    pub fn extract_execution_dag(
        graph: &PropertyGraph,
        target_id: &UniversalID,
    ) -> Result<ExecutionDag, anyhow::Error> {
        let mut dag = ExecutionDag {
            root_id: target_id.clone(),
            nodes: BTreeMap::new(),
            dependencies: BTreeMap::new(),
        };

        let mut visited = BTreeSet::new();
        let mut visiting = BTreeSet::new();

        Self::dfs(graph, target_id, &mut visited, &mut visiting, &mut dag)?;

        Ok(dag)
    }

    fn dfs(
        graph: &PropertyGraph,
        current_id: &UniversalID,
        visited: &mut BTreeSet<UniversalID>,
        visiting: &mut BTreeSet<UniversalID>,
        dag: &mut ExecutionDag,
    ) -> Result<(), anyhow::Error> {
        if visiting.contains(current_id) {
            return Err(anyhow::anyhow!(
                "CycleDetected: Execution path contains a dependency loop at {:?}",
                current_id
            ));
        }
        if visited.contains(current_id) {
            return Ok(());
        }

        visiting.insert(current_id.clone());

        let node = graph.get_node(current_id).ok_or_else(|| {
            anyhow::anyhow!(
                "Node missing from graph during extraction: {:?}",
                current_id
            )
        })?;

        dag.nodes.insert(current_id.clone(), node.clone());
        let mut deps = BTreeSet::new();

        if let Some(out_edges) = graph.get_out_edges(current_id) {
            for (to_id, edges) in out_edges {
                // If current depends on `to_id`, `to_id` must execute first.
                let has_dependency = edges.iter().any(|e| {
                    matches!(
                        e.relationship,
                        Relationship::DependsOn | Relationship::Requires
                    )
                });
                if has_dependency {
                    deps.insert(to_id.clone());
                    // Recursively explore the dependency
                    Self::dfs(graph, to_id, visited, visiting, dag)?;
                }
            }
        }

        dag.dependencies.insert(current_id.clone(), deps);

        visiting.remove(current_id);
        visited.insert(current_id.clone());

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::graph::edge::{GraphEdge, Relationship};
    use crate::runtime::graph::engine::{GraphMutation, PropertyGraph};
    use crate::runtime::graph::node::{NodeType, WorkNode};
    use crate::runtime::object::{ObjectType, UniversalID};

    #[test]
    fn test_extract_dag_successfully() {
        let mut graph = PropertyGraph::new();

        let id_goal = UniversalID::new(ObjectType::Goal);
        let id_task1 = UniversalID::new(ObjectType::Task);
        let id_task2 = UniversalID::new(ObjectType::Task);

        graph.apply_mutation(GraphMutation::AddNode(WorkNode::new(
            id_goal.clone(),
            NodeType::Goal,
            "Main Goal",
        )));
        graph.apply_mutation(GraphMutation::AddNode(WorkNode::new(
            id_task1.clone(),
            NodeType::Task,
            "Task 1",
        )));
        graph.apply_mutation(GraphMutation::AddNode(WorkNode::new(
            id_task2.clone(),
            NodeType::Task,
            "Task 2",
        )));

        // Goal depends on Task 1 and Task 2
        graph.apply_mutation(GraphMutation::AddEdge {
            from: id_goal.clone(),
            to: id_task1.clone(),
            edge: GraphEdge::new(Relationship::DependsOn),
        });
        graph.apply_mutation(GraphMutation::AddEdge {
            from: id_goal.clone(),
            to: id_task2.clone(),
            edge: GraphEdge::new(Relationship::DependsOn),
        });

        // Task 1 depends on Task 2
        graph.apply_mutation(GraphMutation::AddEdge {
            from: id_task1.clone(),
            to: id_task2.clone(),
            edge: GraphEdge::new(Relationship::DependsOn),
        });

        let dag = DagExtractor::extract_execution_dag(&graph, &id_goal).unwrap();

        assert_eq!(dag.nodes.len(), 3);

        let ready = dag.get_ready_nodes();
        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0], id_task2); // Task 2 has no dependencies
    }

    #[test]
    fn test_cycle_detection() {
        let mut graph = PropertyGraph::new();

        let id_1 = UniversalID::new(ObjectType::Task);
        let id_2 = UniversalID::new(ObjectType::Task);

        graph.apply_mutation(GraphMutation::AddNode(WorkNode::new(
            id_1.clone(),
            NodeType::Task,
            "Task 1",
        )));
        graph.apply_mutation(GraphMutation::AddNode(WorkNode::new(
            id_2.clone(),
            NodeType::Task,
            "Task 2",
        )));

        // Task 1 depends on Task 2
        graph.apply_mutation(GraphMutation::AddEdge {
            from: id_1.clone(),
            to: id_2.clone(),
            edge: GraphEdge::new(Relationship::DependsOn),
        });

        // Task 2 depends on Task 1 (CYCLE)
        graph.apply_mutation(GraphMutation::AddEdge {
            from: id_2.clone(),
            to: id_1.clone(),
            edge: GraphEdge::new(Relationship::DependsOn),
        });

        let err = DagExtractor::extract_execution_dag(&graph, &id_1).unwrap_err();
        assert!(err.to_string().contains("CycleDetected"));
    }
}
