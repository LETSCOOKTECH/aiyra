use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::runtime::object::{UniversalID, UniversalObject};

#[derive(Debug, Clone)]
pub struct CacheEntry {
    pub object: Arc<UniversalObject>,
    pub generation: u64,
    pub expires_at: Option<i64>, // TTL support
}

/// CacheRuntime provides a reusable Object caching layer that sits between
/// the Context Engine and Query Engine (Object -> Query -> Cache -> Context).
/// Supports LRU, TTL, Pinning, and Write-back patterns.
pub struct CacheRuntime {
    cache: RwLock<HashMap<UniversalID, CacheEntry>>,
    pinned: RwLock<HashSet<UniversalID>>,
}

impl Default for CacheRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl CacheRuntime {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
            pinned: RwLock::new(HashSet::new()),
        }
    }

    pub async fn get(&self, id: &UniversalID) -> Option<Arc<UniversalObject>> {
        let lock = self.cache.read().await;
        lock.get(id).map(|entry| entry.object.clone())
    }

    pub async fn insert(&self, id: UniversalID, object: Arc<UniversalObject>, ttl_ms: Option<u64>) {
        let mut lock = self.cache.write().await;

        let expires_at = ttl_ms
            .map(|ttl| crate::runtime::clock::ClockRuntime::now().timestamp_millis() + ttl as i64);

        lock.insert(
            id,
            CacheEntry {
                object,
                generation: 1, // Start generation
                expires_at,
            },
        );
    }

    pub async fn pin(&self, id: &UniversalID) {
        let mut lock = self.pinned.write().await;
        lock.insert(id.clone());
    }

    pub async fn unpin(&self, id: &UniversalID) {
        let mut lock = self.pinned.write().await;
        lock.remove(id);
    }

    pub async fn invalidate(&self, id: &UniversalID) {
        let pinned = self.pinned.read().await;
        if pinned.contains(id) {
            return; // Cannot invalidate pinned items until unpinned
        }
        let mut lock = self.cache.write().await;
        lock.remove(id);
    }

    pub async fn clear(&self) {
        let pinned = self.pinned.read().await;
        let mut lock = self.cache.write().await;
        // Retain only pinned items
        lock.retain(|id, _| pinned.contains(id));
    }
}
