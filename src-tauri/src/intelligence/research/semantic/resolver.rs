use super::models::{EntityType, SemanticEntity};
use crate::intelligence::research::models::{KnowledgeEdge, Provenance, RelationType};
use crate::runtime::object::UniversalID;
use std::collections::HashMap;

pub trait ResolverModule {
    fn resolve(
        &self,
        entity: &SemanticEntity,
        name_to_entity: &HashMap<String, &SemanticEntity>,
    ) -> Vec<KnowledgeEdge>;
}

pub struct HierarchyResolver;
impl ResolverModule for HierarchyResolver {
    fn resolve(
        &self,
        entity: &SemanticEntity,
        name_to_entity: &HashMap<String, &SemanticEntity>,
    ) -> Vec<KnowledgeEdge> {
        let mut edges = Vec::new();
        if let Some(parent_name) = get_parent_module(&entity.name) {
            if let Some(parent) = name_to_entity.get(&parent_name) {
                edges.push(KnowledgeEdge {
                    id: UniversalID::new(crate::runtime::object::id::ObjectType::KnowledgeEdge),
                    source: parent.id.clone(),
                    target: entity.id.clone(),
                    relation: RelationType::Contains,
                    properties: serde_json::json!({}),
                    provenance: Provenance::empty(),
                    hash: String::new(),
                });
            }
        }
        edges
    }
}

pub struct MethodOwnerResolver;
impl ResolverModule for MethodOwnerResolver {
    fn resolve(
        &self,
        entity: &SemanticEntity,
        name_to_entity: &HashMap<String, &SemanticEntity>,
    ) -> Vec<KnowledgeEdge> {
        let mut edges = Vec::new();
        if entity.entity_type == EntityType::Method {
            if let Some(serde_json::Value::String(impl_for)) = entity.metadata.get("impl_for") {
                let struct_name = if let Some(parent_mod) = get_parent_module(&entity.name) {
                    format!("{}::{}", parent_mod, impl_for)
                } else {
                    impl_for.clone()
                };

                if let Some(target) = name_to_entity.get(&struct_name) {
                    edges.push(KnowledgeEdge {
                        id: UniversalID::new(crate::runtime::object::id::ObjectType::KnowledgeEdge),
                        source: target.id.clone(),
                        target: entity.id.clone(),
                        relation: RelationType::Owns,
                        properties: serde_json::json!({}),
                        provenance: Provenance::empty(),
                        hash: String::new(),
                    });
                }
            }
        }
        edges
    }
}

// TODO: Future resolvers to be added: ImportResolver, TraitResolver, CallResolver, ExternalResolver, etc.

pub struct SymbolResolver {
    modules: Vec<Box<dyn ResolverModule>>,
}

impl Default for SymbolResolver {
    fn default() -> Self {
        Self::new()
    }
}

impl SymbolResolver {
    pub fn new() -> Self {
        Self {
            modules: vec![Box::new(HierarchyResolver), Box::new(MethodOwnerResolver)],
        }
    }

    /// Resolves symbols in the semantic IR and generates knowledge graph edges.
    pub fn resolve_symbols(&self, entities: &[SemanticEntity]) -> Vec<KnowledgeEdge> {
        let mut edges = Vec::new();

        let mut name_to_entity = HashMap::new();
        for entity in entities {
            name_to_entity.insert(entity.name.clone(), entity);
        }

        for entity in entities {
            for module in &self.modules {
                edges.extend(module.resolve(entity, &name_to_entity));
            }
        }

        edges
    }
}

fn get_parent_module(full_name: &str) -> Option<String> {
    full_name
        .rfind("::")
        .map(|idx| full_name[..idx].to_string())
}
