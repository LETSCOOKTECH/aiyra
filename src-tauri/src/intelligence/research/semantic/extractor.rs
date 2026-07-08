use super::models::SemanticEntity;
use crate::intelligence::research::parser::ParseResult;
use std::collections::HashMap;
use std::sync::RwLock;

/// Transforms a Language Parser output into Semantic IR.
pub trait SemanticExtractor: Send + Sync {
    fn extract(&self, parse_result: &ParseResult) -> Result<Vec<SemanticEntity>, String>;
}

/// Extractor for Rust ASTs.
pub struct RustExtractor {
    cache: RwLock<HashMap<String, (String, Vec<SemanticEntity>)>>, // File path -> (File Hash, Entities)
}

impl Default for RustExtractor {
    fn default() -> Self {
        Self::new()
    }
}

impl RustExtractor {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }
}

impl SemanticExtractor for RustExtractor {
    fn extract(&self, parse_result: &ParseResult) -> Result<Vec<SemanticEntity>, String> {
        let file_path = parse_result
            .metadata
            .get("file_path")
            .cloned()
            .unwrap_or_else(|| "unknown.rs".to_string());
        let file_hash = parse_result
            .metadata
            .get("file_hash")
            .cloned()
            .unwrap_or_else(|| "".to_string());

        if !file_hash.is_empty() {
            if let Ok(cache) = self.cache.read() {
                if let Some((cached_hash, cached_entities)) = cache.get(&file_path) {
                    if cached_hash == &file_hash {
                        return Ok(cached_entities.clone());
                    }
                }
            }
        }

        let entities = parse_result.entities.clone();

        if !file_hash.is_empty() {
            if let Ok(mut cache) = self.cache.write() {
                cache.insert(file_path, (file_hash, entities.clone()));
            }
        }

        Ok(entities)
    }
}
