use super::models::{KnowledgeGraph, KnowledgeNode, Provenance, Uncertainty};
use crate::runtime::object::metadata::ObjectMetadata;
use crate::runtime::object::payload::ObjectPayload;
use crate::runtime::object::transaction::UnitOfWork;
use crate::runtime::object::{UniversalID, UniversalObject};

pub enum RawFact {
    File {
        path: String,
        language: String,
    },
    Package {
        name: String,
        version: String,
    },
    Dependency {
        from_package: String,
        to_package: String,
    },
    GitStatus {
        modified_files: Vec<String>,
    },
}

pub struct CollectionPipeline;

impl Default for CollectionPipeline {
    fn default() -> Self {
        Self::new()
    }
}

impl CollectionPipeline {
    pub fn new() -> Self {
        Self
    }

    pub fn process_facts(&self, facts: Vec<RawFact>, uow: &mut UnitOfWork) -> UniversalID {
        let mut root_nodes = Vec::new();

        // In a real system, we normalize RawFact into KnowledgeNode/Edge and register them.
        for fact in facts {
            let (node_type, properties) = match fact {
                RawFact::File { path, language } => (
                    "File".to_string(),
                    serde_json::json!({ "path": path, "language": language }),
                ),
                RawFact::Package { name, version } => (
                    "Package".to_string(),
                    serde_json::json!({ "name": name, "version": version }),
                ),
                RawFact::Dependency {
                    from_package,
                    to_package,
                } => (
                    "Dependency".to_string(),
                    serde_json::json!({ "from": from_package, "to": to_package }),
                ),
                RawFact::GitStatus { modified_files } => (
                    "GitStatus".to_string(),
                    serde_json::json!({ "modified": modified_files }),
                ),
            };

            let node_id = UniversalID::new(crate::runtime::object::id::ObjectType::KnowledgeNode);
            let node = KnowledgeNode {
                id: node_id.clone(),
                node_type: node_type.clone(),
                properties,
                provenance: Provenance::empty(),
                uncertainty: Uncertainty {
                    confidence: 1.0,
                    evidence: vec![],
                    sources: vec![],
                },
                hash: String::new(),
            };

            // Wrap node in UniversalObject and register
            let obj = UniversalObject {
                metadata: ObjectMetadata::new(node_id.clone(), "KnowledgeNode"),
                payload: ObjectPayload::KnowledgeNode(serde_json::to_value(&node).unwrap()),
            };
            uow.register_object(obj);
            root_nodes.push(node_id);
        }

        let graph_id = UniversalID::new(crate::runtime::object::id::ObjectType::KnowledgeGraph);
        let mut graph = KnowledgeGraph::empty();
        graph.root_nodes = root_nodes;

        let graph_obj = UniversalObject {
            metadata: ObjectMetadata::new(graph_id.clone(), "KnowledgeGraph"),
            payload: ObjectPayload::KnowledgeGraph(serde_json::to_value(&graph).unwrap()),
        };
        uow.register_object(graph_obj);

        graph_id
    }
}
