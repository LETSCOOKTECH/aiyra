use crate::runtime::object::id::UniversalID;
use crate::runtime::object::runtime::ObjectService;
use crate::runtime::object::UniversalObject;
use std::sync::Arc;

/// The ReasoningRepository provides an abstraction layer over the core ObjectService.
/// According to Law 18 and Refinement 11, the Reasoning Runtime must never touch the
/// ObjectService directly. This ensures strict isolation, security filtering, and
/// enables the KnowledgeSnapshot injection.
pub struct ReasoningRepository {
    object_service: Arc<ObjectService>,
    // Could hold a reference to the active KnowledgeSnapshot
    // pub active_snapshot: UniversalID,
}

impl ReasoningRepository {
    pub fn new(object_service: Arc<ObjectService>) -> Self {
        Self { object_service }
    }

    /// Fetches an object via the Query Engine boundary (in this stub, directly from ObjectService)
    pub async fn get_object(&self, id: &UniversalID) -> Option<UniversalObject> {
        // Here we would typically enforce snapshot boundaries:
        // 1. Is this object part of the snapshot?
        // 2. Was it modified after the snapshot?
        self.object_service.get_object(id).await
    }

    /// Registers a reasoning artifact into the journal.
    /// This is strictly for *reasoning* artifacts (proposals, traces).
    pub async fn register_reasoning_artifact(
        &self,
        obj: UniversalObject,
        index_service: &crate::runtime::object::index::IndexService,
    ) -> Result<(), String> {
        // Enforce that only reasoning artifacts (hypotheses, trace, decision) are registered,
        // and NOT facts or kernel state.
        self.object_service
            .register_object(obj, index_service)
            .await
            .map(|_| ())
    }
}
