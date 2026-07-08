pub mod handle;
pub mod id;
pub mod index;
pub mod metadata;
pub mod payload;
pub mod query;
pub mod runtime;
pub mod schema;
pub mod transaction;

pub use handle::ObjectHandle;
pub use id::{ObjectType, UniversalID};
pub use metadata::{
    LifecycleEvent, LifecycleState, ObjectMetadata, ObjectSchema, ObjectVersion, PermissionPolicy,
    Reference,
};
pub use payload::ObjectPayload;
pub use runtime::{ObjectEvent, ObjectRuntime, ObjectService};
pub use transaction::UnitOfWork;

use crate::kernel::hash::CanonicalHash;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversalObject {
    pub metadata: ObjectMetadata,
    pub payload: ObjectPayload,
}

impl UniversalObject {
    pub fn compute_hash(&self) -> String {
        self.canonical_hash()
    }

    pub fn update_hash(&mut self) {
        self.metadata.hash = self.compute_hash();
    }
}
