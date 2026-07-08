use crate::runtime::object::index::IndexService;
use crate::runtime::object::runtime::{ObjectEvent, ObjectService};
use crate::runtime::object::{UniversalID, UniversalObject};

pub struct UnitOfWork<'a> {
    object_service: &'a ObjectService,
    index_service: &'a IndexService,
    pending_objects: Vec<UniversalObject>,
    pending_deletes: Vec<UniversalID>,
}

impl<'a> UnitOfWork<'a> {
    pub fn new(object_service: &'a ObjectService, index_service: &'a IndexService) -> Self {
        Self {
            object_service,
            index_service,
            pending_objects: Vec::new(),
            pending_deletes: Vec::new(),
        }
    }

    pub fn register_object(&mut self, object: UniversalObject) {
        self.pending_objects.push(object);
    }

    pub fn delete_object(&mut self, id: UniversalID) {
        self.pending_deletes.push(id);
    }

    #[allow(clippy::needless_range_loop)]
    pub async fn commit(self) -> Result<Vec<UniversalID>, String> {
        let mut ids = Vec::new();

        let mut prepared = Vec::new();
        for mut obj in self.pending_objects {
            obj.metadata.updated_at = crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_millis() as u64;
            obj.update_hash();
            ids.push(obj.metadata.id.clone());
            prepared.push(obj);
        }

        // Batch insert to ObjectService
        self.object_service.batch_insert(prepared.clone()).await?;

        // Update Indexes
        for (i, obj) in prepared.iter().enumerate() {
            if let Err(e) = self.index_service.index_object(obj).await {
                // ROLLBACK: Remove successfully indexed
                for j in 0..i {
                    let _ = self.index_service.remove_object(&prepared[j]).await;
                }
                // ROLLBACK: Remove from ObjectService
                for obj_to_remove in &prepared {
                    self.object_service
                        .delete_object(&obj_to_remove.metadata.id)
                        .await;
                }
                return Err(format!("Index failed, transaction rolled back: {}", e));
            }
        }

        // Process Deletes
        let mut processed_deletes = Vec::new();
        for del_id in &self.pending_deletes {
            if let Some(obj) = self.object_service.get_object(del_id).await {
                if let Err(e) = self.index_service.remove_object(&obj).await {
                    // ROLLBACK: Re-insert processed deletes
                    for deleted_obj in &processed_deletes {
                        let _ = self.index_service.index_object(deleted_obj).await;
                        let _ = self
                            .object_service
                            .batch_insert(vec![deleted_obj.clone()])
                            .await;
                    }
                    // ROLLBACK: Remove newly inserted
                    for inserted_obj in &prepared {
                        let _ = self.index_service.remove_object(inserted_obj).await;
                        self.object_service
                            .delete_object(&inserted_obj.metadata.id)
                            .await;
                    }
                    return Err(format!(
                        "Index removal failed, transaction rolled back: {}",
                        e
                    ));
                }
                self.object_service.delete_object(del_id).await;
                processed_deletes.push(obj);
            }
        }

        // Emit events only after full success
        for id in &ids {
            self.object_service
                .emit(ObjectEvent::Created(id.clone()))
                .await;
        }
        for obj in &processed_deletes {
            self.object_service
                .emit(ObjectEvent::Deleted(obj.metadata.id.clone()))
                .await;
        }

        Ok(ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::data_platform::DataPlatform;
    use crate::runtime::object::index::IndexService;
    use crate::runtime::object::metadata::ObjectMetadata;
    use crate::runtime::object::runtime::ObjectService;
    use crate::runtime::object::{ObjectPayload, ObjectType, UniversalID, UniversalObject};
    use crate::runtime::storage::StorageService;

    #[tokio::test]
    async fn test_transaction_rollback() {
        let storage = StorageService::new_test().await;
        let data_platform = DataPlatform::new(storage);
        let handle = data_platform.state_handle();
        handle.initialize().await.unwrap();

        let object_service = ObjectService::new(handle);
        let index_service = IndexService::new();

        let mut tx = UnitOfWork::new(&object_service, &index_service);

        let metadata = ObjectMetadata::new(UniversalID::new(ObjectType::Task), "aiyra.core.test");
        let obj = UniversalObject {
            metadata,
            payload: ObjectPayload::Task(serde_json::json!({})),
        };
        tx.register_object(obj.clone());

        // This should succeed
        let res = tx.commit().await;
        assert!(res.is_ok());

        assert!(object_service.get_object(&obj.metadata.id).await.is_some());
    }
}
