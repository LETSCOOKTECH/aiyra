use super::{Analyzer, AnalyzerResult};
use crate::graph::UniversalGraph;
use std::collections::{HashMap, HashSet};

pub struct DependencyAnalyzer;

impl Analyzer for DependencyAnalyzer {
    fn analyze(&self, graph: &UniversalGraph) -> AnalyzerResult {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();

        for (u, v) in &graph.edges {
            adj.entry(u.as_str()).or_default().push(v.as_str());
        }

        let mut visited = HashSet::new();
        let mut rec_stack = HashSet::new();
        let mut violations = Vec::new();

        fn dfs<'a>(
            node: &'a str,
            adj: &HashMap<&'a str, Vec<&'a str>>,
            visited: &mut HashSet<&'a str>,
            rec_stack: &mut HashSet<&'a str>,
            violations: &mut Vec<String>,
        ) -> bool {
            if !visited.contains(node) {
                visited.insert(node);
                rec_stack.insert(node);

                if let Some(neighbors) = adj.get(node) {
                    for &neighbor in neighbors {
                        if !visited.contains(neighbor)
                            && dfs(neighbor, adj, visited, rec_stack, violations)
                        {
                            violations.push(format!(
                                "Circular dependency involving: {} -> {}",
                                node, neighbor
                            ));
                            return true;
                        } else if rec_stack.contains(neighbor) {
                            violations.push(format!(
                                "Circular dependency detected backedge: {} -> {}",
                                node, neighbor
                            ));
                            return true;
                        }
                    }
                }
            }
            rec_stack.remove(node);
            false
        }

        for node in &graph.nodes {
            if !visited.contains(node.as_str()) {
                dfs(
                    node.as_str(),
                    &adj,
                    &mut visited,
                    &mut rec_stack,
                    &mut violations,
                );
            }
        }

        let score = if violations.is_empty() {
            100
        } else {
            100 - (violations.len() as u32 * 20).min(100)
        };

        AnalyzerResult { score, violations }
    }
}
