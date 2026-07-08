use async_trait::async_trait;
use std::any::Any;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

use super::{ObjectType, UniversalID, UniversalObject};

pub struct IndexService {
    tag_index: Arc<RwLock<HashMap<String, HashSet<UniversalID>>>>,
    owner_index: Arc<RwLock<HashMap<String, HashSet<UniversalID>>>>,
    type_index: Arc<RwLock<HashMap<ObjectType, HashSet<UniversalID>>>>,
    source_index: Arc<RwLock<HashMap<UniversalID, HashSet<UniversalID>>>>,
    target_index: Arc<RwLock<HashMap<UniversalID, HashSet<UniversalID>>>>,
}

impl Default for IndexService {
    fn default() -> Self {
        Self::new()
    }
}

impl IndexService {
    pub fn new() -> Self {
        Self {
            tag_index: Arc::new(RwLock::new(HashMap::new())),
            owner_index: Arc::new(RwLock::new(HashMap::new())),
            type_index: Arc::new(RwLock::new(HashMap::new())),
            source_index: Arc::new(RwLock::new(HashMap::new())),
            target_index: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn index_object(&self, object: &UniversalObject) -> Result<(), String> {
        let id = object.metadata.id.clone();

        let mut owner_idx = self.owner_index.write().await;
        owner_idx
            .entry(object.metadata.owner_runtime.clone())
            .or_insert_with(HashSet::new)
            .insert(id.clone());

        let mut tag_idx = self.tag_index.write().await;
        for tag in &object.metadata.tags {
            tag_idx
                .entry(tag.clone())
                .or_insert_with(HashSet::new)
                .insert(id.clone());
        }

        // We can infer type from the ID prefix or Payload type. For now, assuming payload type matches the ID.
        let mut type_idx = self.type_index.write().await;
        let obj_type = match &object.payload {
            super::ObjectPayload::Mission(_) => ObjectType::Mission,
            super::ObjectPayload::Goal(_) => ObjectType::Goal,
            super::ObjectPayload::Task(_) => ObjectType::Task,
            super::ObjectPayload::Decision(_) => ObjectType::Decision,
            super::ObjectPayload::Memory(_) => ObjectType::Memory,
            super::ObjectPayload::Artifact(_) => ObjectType::Artifact,
            super::ObjectPayload::Research(_) => ObjectType::Research,
            super::ObjectPayload::Prompt(_) => ObjectType::Prompt,
            super::ObjectPayload::Model(_) => ObjectType::Model,
            super::ObjectPayload::Capability(_) => ObjectType::Capability,
            super::ObjectPayload::Skill(_) => ObjectType::Skill,
            super::ObjectPayload::Workflow(_) => ObjectType::Workflow,
            super::ObjectPayload::Policy(_) => ObjectType::Policy,
            super::ObjectPayload::Verification(_) => ObjectType::Verification,
            super::ObjectPayload::Evaluation(_) => ObjectType::Evaluation,
            super::ObjectPayload::KnowledgeGraph(_) => ObjectType::KnowledgeGraph,
            super::ObjectPayload::KnowledgeNode(_) => ObjectType::KnowledgeNode,
            super::ObjectPayload::KnowledgeEdge(edge_val) => {
                if let Ok(edge) = serde_json::from_value::<
                    crate::intelligence::research::models::KnowledgeEdge,
                >(edge_val.clone())
                {
                    let mut s_idx = self.source_index.write().await;
                    s_idx
                        .entry(edge.source)
                        .or_insert_with(HashSet::new)
                        .insert(id.clone());

                    let mut t_idx = self.target_index.write().await;
                    t_idx
                        .entry(edge.target)
                        .or_insert_with(HashSet::new)
                        .insert(id.clone());
                }
                ObjectType::KnowledgeEdge
            }
            super::ObjectPayload::Resource(_) => ObjectType::Resource,
            super::ObjectPayload::Unknown(_) => ObjectType::Unknown,
        };
        type_idx
            .entry(obj_type)
            .or_insert_with(HashSet::new)
            .insert(id.clone());

        Ok(())
    }

    pub async fn remove_object(&self, obj: &UniversalObject) -> Result<(), String> {
        let id = &obj.metadata.id;

        // Remove from tag index
        let mut tag_idx = self.tag_index.write().await;
        for tag in &obj.metadata.tags {
            if let Some(set) = tag_idx.get_mut(tag) {
                set.remove(id);
            }
        }

        // Remove from owner index
        let owner = &obj.metadata.owner_runtime;
        let mut owner_idx = self.owner_index.write().await;
        if let Some(set) = owner_idx.get_mut(owner) {
            set.remove(id);
        }

        // Remove from type index & source/target indices for edges
        let mut type_idx = self.type_index.write().await;
        let obj_type = match &obj.payload {
            super::ObjectPayload::Mission(_) => ObjectType::Mission,
            super::ObjectPayload::Goal(_) => ObjectType::Goal,
            super::ObjectPayload::Task(_) => ObjectType::Task,
            super::ObjectPayload::Decision(_) => ObjectType::Decision,
            super::ObjectPayload::Memory(_) => ObjectType::Memory,
            super::ObjectPayload::Artifact(_) => ObjectType::Artifact,
            super::ObjectPayload::Research(_) => ObjectType::Research,
            super::ObjectPayload::Prompt(_) => ObjectType::Prompt,
            super::ObjectPayload::Model(_) => ObjectType::Model,
            super::ObjectPayload::Capability(_) => ObjectType::Capability,
            super::ObjectPayload::Skill(_) => ObjectType::Skill,
            super::ObjectPayload::Workflow(_) => ObjectType::Workflow,
            super::ObjectPayload::Policy(_) => ObjectType::Policy,
            super::ObjectPayload::Verification(_) => ObjectType::Verification,
            super::ObjectPayload::Evaluation(_) => ObjectType::Evaluation,
            super::ObjectPayload::KnowledgeGraph(_) => ObjectType::KnowledgeGraph,
            super::ObjectPayload::KnowledgeNode(_) => ObjectType::KnowledgeNode,
            super::ObjectPayload::KnowledgeEdge(edge_val) => {
                if let Ok(edge) = serde_json::from_value::<
                    crate::intelligence::research::models::KnowledgeEdge,
                >(edge_val.clone())
                {
                    let mut s_idx = self.source_index.write().await;
                    if let Some(set) = s_idx.get_mut(&edge.source) {
                        set.remove(id);
                    }

                    let mut t_idx = self.target_index.write().await;
                    if let Some(set) = t_idx.get_mut(&edge.target) {
                        set.remove(id);
                    }
                }
                ObjectType::KnowledgeEdge
            }
            super::ObjectPayload::Resource(_) => ObjectType::Resource,
            super::ObjectPayload::Unknown(_) => ObjectType::Unknown,
        };
        if let Some(set) = type_idx.get_mut(&obj_type) {
            set.remove(id);
        }

        Ok(())
    }

    pub async fn find_by_tag(&self, tag: &str) -> Vec<UniversalID> {
        self.tag_index
            .read()
            .await
            .get(tag)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect()
    }

    pub async fn find_by_owner(&self, owner: &str) -> Vec<UniversalID> {
        self.owner_index
            .read()
            .await
            .get(owner)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect()
    }

    pub async fn find_by_type(&self, obj_type: ObjectType) -> Vec<UniversalID> {
        self.type_index
            .read()
            .await
            .get(&obj_type)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect()
    }

    pub async fn find_edges_by_source(&self, source: &UniversalID) -> Vec<UniversalID> {
        self.source_index
            .read()
            .await
            .get(source)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect()
    }

    pub async fn find_edges_by_target(&self, target: &UniversalID) -> Vec<UniversalID> {
        self.target_index
            .read()
            .await
            .get(target)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .collect()
    }
}

pub struct IndexRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for IndexRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.index")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for IndexRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("IndexService".to_string());
        contract
    }

    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let service = Arc::new(IndexService::new());
        container
            .register(ServiceScope::Singleton, "IndexService", service)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;
        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(HashMap::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::object::metadata::ObjectMetadata;
    use crate::runtime::object::{ObjectPayload, ObjectType, UniversalID, UniversalObject};

    #[tokio::test]
    async fn test_index_rebuild_and_compare() {
        let index_service = IndexService::new();

        let mut metadata =
            ObjectMetadata::new(UniversalID::new(ObjectType::Task), "aiyra.core.test");
        metadata.tags.insert("test-tag".to_string());

        let mut obj = UniversalObject {
            metadata,
            payload: ObjectPayload::Task(serde_json::json!({})),
        };
        obj.update_hash();

        // 1. Index the object
        index_service.index_object(&obj).await.unwrap();

        // 2. Query it back
        let tag_res = index_service.find_by_tag("test-tag").await;
        assert_eq!(tag_res.len(), 1);
        assert_eq!(tag_res[0], obj.metadata.id);

        let type_res = index_service.find_by_type(ObjectType::Task).await;
        assert_eq!(type_res.len(), 1);
        assert_eq!(type_res[0], obj.metadata.id);

        let owner_res = index_service.find_by_owner("aiyra.core.test").await;
        assert_eq!(owner_res.len(), 1);
        assert_eq!(owner_res[0], obj.metadata.id);

        // 3. Remove the object
        index_service.remove_object(&obj).await.unwrap();

        // 4. Ensure it is gone
        let tag_res2 = index_service.find_by_tag("test-tag").await;
        assert_eq!(tag_res2.len(), 0);

        let type_res2 = index_service.find_by_type(ObjectType::Task).await;
        assert_eq!(type_res2.len(), 0);

        let owner_res2 = index_service.find_by_owner("aiyra.core.test").await;
        assert_eq!(owner_res2.len(), 0);
    }
}
