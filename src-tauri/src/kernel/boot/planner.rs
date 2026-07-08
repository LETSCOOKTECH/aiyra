use crate::kernel::boot::graph::BootGraph;
use crate::kernel::universal::RuntimeId;
use crate::kernel::KernelError;
use crate::kernel::KernelResult;
use std::collections::{HashMap, VecDeque};

#[derive(Debug, Clone)]
pub struct ExecutionPlan {
    pub sorted_nodes: Vec<RuntimeId>,
    pub indegrees: HashMap<RuntimeId, usize>,
    pub adj_list: HashMap<RuntimeId, Vec<RuntimeId>>,
}

pub struct BootPlanner {
    graph: BootGraph,
}

impl BootPlanner {
    pub fn new(graph: BootGraph) -> Self {
        Self { graph }
    }

    /// Implement Kahn's Algorithm for topological sorting
    pub fn generate_execution_plan(&self) -> KernelResult<ExecutionPlan> {
        let mut in_degree: HashMap<RuntimeId, usize> = HashMap::new();
        let mut adj_list: HashMap<RuntimeId, Vec<RuntimeId>> = HashMap::new();

        // Initialize structures
        for id in self.graph.nodes.keys() {
            in_degree.insert(id.clone(), 0);
            adj_list.insert(id.clone(), Vec::new());
        }

        // Populate edges
        for (from, to) in &self.graph.edges {
            if let Some(list) = adj_list.get_mut(from) {
                list.push(to.clone());
            }
            if let Some(deg) = in_degree.get_mut(to) {
                *deg += 1;
            }
        }

        let initial_indegrees = in_degree.clone();

        let mut queue = VecDeque::new();
        for (id, &deg) in &in_degree {
            if deg == 0 {
                queue.push_back(id.clone());
            }
        }

        let mut sorted = Vec::new();
        while let Some(node) = queue.pop_front() {
            sorted.push(node.clone());
            if let Some(neighbors) = adj_list.get(&node) {
                for neighbor in neighbors {
                    let deg = in_degree.get_mut(neighbor).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push_back(neighbor.clone());
                    }
                }
            }
        }

        if sorted.len() != self.graph.nodes.len() {
            // Cycle detected. Find exactly which nodes are in the cycle.
            let unresolved: Vec<RuntimeId> = in_degree
                .iter()
                .filter(|(_, &deg)| deg > 0)
                .map(|(id, _)| id.clone())
                .collect();

            return Err(KernelError::SystemError(format!(
                "Cyclic dependency detected in boot graph. Unresolved nodes indicating a cycle: {:?}", 
                unresolved
            )));
        }

        Ok(ExecutionPlan {
            sorted_nodes: sorted,
            indegrees: initial_indegrees,
            adj_list,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::boot::graph::BootNode;

    fn mock_node(id: &str) -> BootNode {
        BootNode {
            id: RuntimeId::from(id),
            component_type: "Test".into(),
            critical_path: false,
        }
    }

    #[test]
    fn test_kahn_sort_valid() {
        let mut graph = BootGraph::new();
        graph.add_node(mock_node("A"));
        graph.add_node(mock_node("B"));
        graph.add_node(mock_node("C"));
        graph.add_node(mock_node("D"));

        // A -> B -> C
        // A -> D -> C
        graph.add_edge(RuntimeId::from("A"), RuntimeId::from("B"));
        graph.add_edge(RuntimeId::from("B"), RuntimeId::from("C"));
        graph.add_edge(RuntimeId::from("A"), RuntimeId::from("D"));
        graph.add_edge(RuntimeId::from("D"), RuntimeId::from("C"));

        let planner = BootPlanner::new(graph);
        let plan = planner.generate_execution_plan().unwrap();

        assert_eq!(plan.sorted_nodes.len(), 4);
        assert_eq!(plan.sorted_nodes[0], RuntimeId::from("A"));
        assert_eq!(plan.sorted_nodes[3], RuntimeId::from("C"));
    }

    #[test]
    fn test_kahn_cycle_detection() {
        let mut graph = BootGraph::new();
        graph.add_node(mock_node("A"));
        graph.add_node(mock_node("B"));
        graph.add_node(mock_node("C"));

        // A -> B -> C -> A
        graph.add_edge(RuntimeId::from("A"), RuntimeId::from("B"));
        graph.add_edge(RuntimeId::from("B"), RuntimeId::from("C"));
        graph.add_edge(RuntimeId::from("C"), RuntimeId::from("A"));

        let planner = BootPlanner::new(graph);
        let err = planner.generate_execution_plan().unwrap_err();

        if let KernelError::SystemError(msg) = err {
            assert!(msg.contains("Cyclic dependency"));
            assert!(msg.contains("A"));
            assert!(msg.contains("B"));
            assert!(msg.contains("C"));
        } else {
            panic!("Expected SystemError");
        }
    }
}
