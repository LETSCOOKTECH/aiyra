use serde::{Deserialize, Serialize};

use super::id::UniversalID;

/// ObjectHandle acts like an Arc for an OS-level object.
/// Instead of passing full objects around, or passing plain Strings/IDs,
/// runtimes pass ObjectHandles. A handle contains the ID and can lazily
/// fetch the object from the Object Runtime when `resolve()` is called.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectHandle<T = ()> {
    pub id: UniversalID,
    pub generation: u64,
    pub object_type: String,
    #[serde(skip)]
    _marker: std::marker::PhantomData<T>,
}

impl<T> ObjectHandle<T> {
    pub fn new(id: UniversalID, generation: u64, object_type: &str) -> Self {
        Self {
            id,
            generation,
            object_type: object_type.to_string(),
            _marker: std::marker::PhantomData,
        }
    }
}
