use crate::kernel::container::ServiceScope;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DependencyType {
    Requires,
    Optional,
}

#[derive(Debug, Clone)]
pub struct Dependency {
    pub service_id: String,
    pub dep_type: DependencyType,
}

#[derive(Debug, Clone)]
pub struct ServiceNode {
    pub id: String,
    pub provides: Vec<String>,
    pub requires: Vec<Dependency>,
    pub scope: ServiceScope,
}

#[derive(Debug)]
pub enum GraphError {
    CircularDependency(Vec<String>),
    MissingDependency(String, String),
}

pub struct ServiceGraph {
    nodes: HashMap<String, ServiceNode>,
}

impl ServiceGraph {
    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
        }
    }

    pub fn add_service(&mut self, node: ServiceNode) {
        self.nodes.insert(node.id.clone(), node);
    }

    pub fn get_node(&self, id: &str) -> Option<&ServiceNode> {
        self.nodes.get(id)
    }

    pub fn detect_cycles(&self) -> Result<(), GraphError> {
        let mut visited = HashSet::new();
        let mut visiting = HashSet::new();

        for id in self.nodes.keys() {
            if !visited.contains(id) {
                let mut path = Vec::new();
                self.dfs_cycle(id, &mut visited, &mut visiting, &mut path)?;
            }
        }

        Ok(())
    }

    fn dfs_cycle(
        &self,
        id: &str,
        visited: &mut HashSet<String>,
        visiting: &mut HashSet<String>,
        path: &mut Vec<String>,
    ) -> Result<(), GraphError> {
        visiting.insert(id.to_string());
        path.push(id.to_string());

        if let Some(node) = self.nodes.get(id) {
            for dep in &node.requires {
                // Any node that provides this requirement
                let providers: Vec<&String> = self
                    .nodes
                    .iter()
                    .filter(|(k, n)| n.provides.contains(&dep.service_id) || *k == &dep.service_id)
                    .map(|(k, _)| k)
                    .collect();

                for provider in providers {
                    if visiting.contains(provider) {
                        path.push(provider.to_string());
                        return Err(GraphError::CircularDependency(path.clone()));
                    }
                    if !visited.contains(provider) {
                        self.dfs_cycle(provider, visited, visiting, path)?;
                    }
                }
            }
        }

        path.pop();
        visiting.remove(id);
        visited.insert(id.to_string());
        Ok(())
    }

    pub fn generate_boot_plan(&self) -> Result<Vec<String>, GraphError> {
        self.detect_cycles()?;

        let mut in_degree: HashMap<String, usize> = HashMap::new();
        let mut adj: HashMap<String, Vec<String>> = HashMap::new();

        for id in self.nodes.keys() {
            in_degree.insert(id.clone(), 0);
            adj.insert(id.clone(), Vec::new());
        }

        for (id, node) in &self.nodes {
            for dep in &node.requires {
                let providers: Vec<&String> = self
                    .nodes
                    .iter()
                    .filter(|(k, n)| n.provides.contains(&dep.service_id) || *k == &dep.service_id)
                    .map(|(k, _)| k)
                    .collect();

                if providers.is_empty() && dep.dep_type == DependencyType::Requires {
                    return Err(GraphError::MissingDependency(
                        id.clone(),
                        dep.service_id.clone(),
                    ));
                }

                for provider in providers {
                    // id depends on provider, so provider must boot before id
                    adj.get_mut(provider).unwrap().push(id.clone());
                    *in_degree.get_mut(id).unwrap() += 1;
                }
            }
        }

        let mut queue = Vec::new();
        for (id, &deg) in &in_degree {
            if deg == 0 {
                queue.push(id.clone());
            }
        }

        let mut plan = Vec::new();

        while !queue.is_empty() {
            queue.sort(); // Deterministic ordering
            let current = queue.remove(0);
            plan.push(current.clone());

            if let Some(neighbors) = adj.get(&current) {
                for next in neighbors {
                    let deg = in_degree.get_mut(next).unwrap();
                    *deg -= 1;
                    if *deg == 0 {
                        queue.push(next.clone());
                    }
                }
            }
        }

        Ok(plan)
    }

    pub fn generate_execution_plan(&self) -> Result<Vec<String>, GraphError> {
        // Execution plan follows the boot plan
        self.generate_boot_plan()
    }

    pub fn generate_shutdown_plan(&self) -> Result<Vec<String>, GraphError> {
        let mut plan = self.generate_boot_plan()?;
        plan.reverse();
        Ok(plan)
    }

    pub fn generate_restart_plan(&self, crashed_service: &str) -> Result<Vec<String>, GraphError> {
        self.detect_cycles()?;

        let mut adj: HashMap<String, Vec<String>> = HashMap::new();
        for id in self.nodes.keys() {
            adj.insert(id.clone(), Vec::new());
        }

        for (id, node) in &self.nodes {
            for dep in &node.requires {
                let providers: Vec<&String> = self
                    .nodes
                    .iter()
                    .filter(|(k, n)| n.provides.contains(&dep.service_id) || *k == &dep.service_id)
                    .map(|(k, _)| k)
                    .collect();

                for provider in providers {
                    // id depends on provider
                    adj.get_mut(provider).unwrap().push(id.clone());
                }
            }
        }

        let mut visited = HashSet::new();
        let mut queue = vec![crashed_service.to_string()];

        while !queue.is_empty() {
            let current = queue.remove(0);
            if !visited.contains(&current) {
                visited.insert(current.clone());
                if let Some(neighbors) = adj.get(&current) {
                    queue.extend(neighbors.clone());
                }
            }
        }

        let boot_plan = self.generate_boot_plan()?;
        let mut restart_plan = Vec::new();

        // Restart in topological order
        for id in boot_plan {
            if visited.contains(&id) {
                restart_plan.push(id);
            }
        }

        Ok(restart_plan)
    }
}
