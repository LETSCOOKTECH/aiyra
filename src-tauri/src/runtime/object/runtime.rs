use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::data_platform::DataPlatform;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

use super::{UniversalID, UniversalObject};

#[derive(Debug, Clone)]
pub enum ObjectEvent {
    Created(UniversalID),
    Updated(UniversalID),
    Deleted(UniversalID),
    Archived(UniversalID),
}

#[allow(clippy::type_complexity)]
pub struct ObjectService {
    handle: crate::kernel::data_platform::StateDataHandle,
    objects: Arc<RwLock<HashMap<UniversalID, UniversalObject>>>,
    event_subscribers: Arc<RwLock<Vec<Box<dyn Fn(ObjectEvent) + Send + Sync>>>>,
}

impl ObjectService {
    pub fn new(handle: crate::kernel::data_platform::StateDataHandle) -> Self {
        Self {
            handle,
            objects: Arc::new(RwLock::new(HashMap::new())),
            event_subscribers: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn load_objects_from_db(&self) -> Result<(), String> {
        let db_objects = self.handle.retrieve_all_objects().await?;
        let mut store = self.objects.write().await;
        for (data_str, _) in db_objects {
            if let Ok(obj) = serde_json::from_str::<UniversalObject>(&data_str) {
                store.insert(obj.metadata.id.clone(), obj);
            }
        }
        Ok(())
    }

    pub async fn register_object(
        &self,
        mut object: UniversalObject,
        index_service: &crate::runtime::object::index::IndexService,
    ) -> Result<UniversalID, String> {
        let id = object.metadata.id.clone();

        object.metadata.updated_at = crate::kernel::deterministic::global_seed()
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        object.update_hash();

        // 1. Persist to DB
        let serialized = serde_json::to_string(&object).map_err(|e| e.to_string())?;
        self.handle
            .store_object(
                id.as_str(),
                &object.metadata.owner_runtime,
                &format!("{:?}", object.payload),
                &serialized,
                object.metadata.updated_at,
            )
            .await?;

        // 2. Register in memory
        self.objects
            .write()
            .await
            .insert(id.clone(), object.clone());

        // 3. Update Index
        index_service.index_object(&object).await?;

        // 4. Commit - Fire Events
        self.emit(ObjectEvent::Created(id.clone())).await;

        Ok(id)
    }

    pub async fn batch_insert(&self, objects: Vec<UniversalObject>) -> Result<(), String> {
        let mut store = self.objects.write().await;
        for obj in objects {
            let id = obj.metadata.id.clone();
            let serialized = serde_json::to_string(&obj).map_err(|e| e.to_string())?;
            self.handle
                .store_object(
                    id.as_str(),
                    &obj.metadata.owner_runtime,
                    &format!("{:?}", obj.payload),
                    &serialized,
                    obj.metadata.updated_at,
                )
                .await?;
            store.insert(id, obj);
        }
        Ok(())
    }

    pub async fn get_object(&self, id: &UniversalID) -> Option<UniversalObject> {
        self.objects.read().await.get(id).cloned()
    }

    pub async fn delete_object(&self, id: &UniversalID) -> Option<UniversalObject> {
        let deleted = self.objects.write().await.remove(id);
        if let Some(obj) = deleted {
            let _ = self.handle.delete_object(id.as_str()).await;
            self.emit(ObjectEvent::Deleted(id.clone())).await;
            Some(obj)
        } else {
            None
        }
    }

    pub async fn update_object(
        &self,
        mut object: UniversalObject,
        index_service: &crate::runtime::object::index::IndexService,
    ) -> Result<UniversalID, String> {
        let id = object.metadata.id.clone();

        if !self.objects.read().await.contains_key(&id) {
            return Err("Object does not exist".to_string());
        }

        object.metadata.updated_at = crate::kernel::deterministic::global_seed()
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        object.update_hash();

        // 1. Persist to DB
        let serialized = serde_json::to_string(&object).map_err(|e| e.to_string())?;
        self.handle
            .store_object(
                id.as_str(),
                &object.metadata.owner_runtime,
                &format!("{:?}", object.payload),
                &serialized,
                object.metadata.updated_at,
            )
            .await?;

        // 2. Memory
        self.objects
            .write()
            .await
            .insert(id.clone(), object.clone());

        // 3. Index
        index_service.index_object(&object).await?;

        // 4. Emit
        self.emit(ObjectEvent::Updated(id.clone())).await;

        Ok(id)
    }

    pub async fn garbage_collect(&self, older_than_timestamp: u64) -> usize {
        let mut store = self.objects.write().await;
        let mut to_remove = Vec::new();

        for (id, obj) in store.iter() {
            if obj.metadata.updated_at < older_than_timestamp {
                to_remove.push(id.clone());
            }
        }

        for id in &to_remove {
            store.remove(id);
            let _ = self.handle.delete_object(id.as_str()).await;
        }

        for id in &to_remove {
            self.emit(ObjectEvent::Deleted(id.clone())).await;
        }

        to_remove.len()
    }

    pub async fn emit(&self, event: ObjectEvent) {
        let subs = self.event_subscribers.read().await;
        for sub in subs.iter() {
            sub(event.clone());
        }
    }
}

pub struct ObjectRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ObjectRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.object")),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage"))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ObjectRuntime {
    fn contract(&self) -> RuntimeContract {
        let mut contract = RuntimeContract::empty(&self.id.0);
        contract.capabilities.push("ObjectService".to_string());
        contract
    }

    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let data_platform = container
            .resolve::<DataPlatform>(ServiceScope::Singleton)
            .await
            .map_err(|e| {
                RuntimeError::DependencyMissing(format!("DataPlatform missing: {:?}", e))
            })?;

        let handle = data_platform.state_handle();
        handle.initialize().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("StateDataHandle init failed: {}", e))
        })?;

        let service = Arc::new(ObjectService::new(handle));

        // Load existing objects
        service.load_objects_from_db().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("Failed to load objects: {}", e))
        })?;

        container
            .register(ServiceScope::Singleton, "ObjectService", service)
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
