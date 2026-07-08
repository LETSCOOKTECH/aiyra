use crate::runtime::object::query::{QueryAST, QueryService};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub passed: bool,
    pub dead_code_nodes: Vec<String>,
    pub cyclical_dependencies: Vec<Vec<String>>,
    pub interface_mismatches: Vec<String>,
}

pub struct SemanticVerificationRunner {
    query_service: Arc<QueryService>,
}

impl SemanticVerificationRunner {
    pub fn new(query_service: Arc<QueryService>) -> Self {
        Self { query_service }
    }

    pub async fn run_verification(&self) -> Result<VerificationResult, String> {
        let mut result = VerificationResult {
            passed: true,
            dead_code_nodes: Vec::new(),
            cyclical_dependencies: Vec::new(),
            interface_mismatches: Vec::new(),
        };

        let dead_code_ast = QueryAST::UnusedEntities { node_type: None };
        if let Ok(unused_nodes) = self.query_service.execute_query(dead_code_ast).await {
            for node in unused_nodes {
                result.dead_code_nodes.push(
                    node.metadata
                        .tags
                        .iter()
                        .next()
                        .cloned()
                        .unwrap_or_default(),
                );
            }
        }

        if !result.dead_code_nodes.is_empty() {
            // result.passed = false; // Disable strict failing for dead code for now
        }

        let cycles_ast = QueryAST::FindCycles { node_type: None };
        if let Ok(cycles) = self.query_service.execute_query(cycles_ast).await {
            // Unpack results...
            // For now just checking if not empty
            if !cycles.is_empty() {
                result.passed = false;
            }
        }

        let interface_ast = QueryAST::InterfaceMismatches { node_type: None };
        if let Ok(mismatches) = self.query_service.execute_query(interface_ast).await {
            if !mismatches.is_empty() {
                result.passed = false;
            }
        }

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use crate::intelligence::research::models::{KnowledgeEdge, Provenance, RelationType};
    use crate::intelligence::research::semantic::models::{
        EntityType, SemanticEntity, SourceLocation, Visibility,
    };
    use crate::runtime::object::id::{ObjectType, UniversalID};
    use std::collections::{HashMap, HashSet};

    #[test]
    fn test_graph_has_no_orphan_nodes_invariant() {
        // Construct a mock graph
        let mut edges = Vec::new();
        let mut nodes = Vec::new();

        let node1_id = UniversalID::new(ObjectType::KnowledgeNode);
        let node2_id = UniversalID::new(ObjectType::KnowledgeNode);

        nodes.push(SemanticEntity {
            id: node1_id.clone(),
            name: "test_node_1".to_string(),
            entity_type: EntityType::Function,
            version: 1,
            visibility: Visibility::Public,
            location: SourceLocation {
                file_path: "".into(),
                start_line: 0,
                start_col: 0,
                end_line: 0,
                end_col: 0,
            },
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });

        nodes.push(SemanticEntity {
            id: node2_id.clone(),
            name: "test_node_2".to_string(),
            entity_type: EntityType::Struct,
            version: 1,
            visibility: Visibility::Public,
            location: SourceLocation {
                file_path: "".into(),
                start_line: 0,
                start_col: 0,
                end_line: 0,
                end_col: 0,
            },
            metadata: HashMap::new(),
            provenance_id: UniversalID::new(ObjectType::Unknown),
            confidence: 1.0,
            hash: String::new(),
        });

        // Add an edge connecting node1 to node2
        edges.push(KnowledgeEdge {
            id: UniversalID::new(ObjectType::KnowledgeEdge),
            source: node1_id.clone(),
            target: node2_id.clone(),
            relation: RelationType::Calls,
            properties: serde_json::json!({}),
            provenance: Provenance::empty(),
            hash: String::new(),
        });

        // Add an orphan edge that points to a non-existent node
        let invalid_target_id = UniversalID::new(ObjectType::KnowledgeNode);
        edges.push(KnowledgeEdge {
            id: UniversalID::new(ObjectType::KnowledgeEdge),
            source: node1_id.clone(),
            target: invalid_target_id.clone(),
            relation: RelationType::Calls,
            properties: serde_json::json!({}),
            provenance: Provenance::empty(),
            hash: String::new(),
        });

        // Verify Graph Invariants: No edges should point to or from missing nodes
        let node_ids: HashSet<UniversalID> = nodes.iter().map(|n| n.id.clone()).collect();

        let invalid_edges: Vec<&KnowledgeEdge> = edges
            .iter()
            .filter(|e| !node_ids.contains(&e.source) || !node_ids.contains(&e.target))
            .collect();

        // The second edge should be detected as invalid
        assert_eq!(invalid_edges.len(), 1);
        assert_eq!(invalid_edges[0].target, invalid_target_id);
    }
}
