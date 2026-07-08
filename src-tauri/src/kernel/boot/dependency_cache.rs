use crate::kernel::KernelError;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct DependencyCache {
    cache: Arc<RwLock<HashMap<String, Vec<u8>>>>,
}

impl Default for DependencyCache {
    fn default() -> Self {
        Self::new()
    }
}

impl DependencyCache {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn get_dependency(&self, url_or_path: &str) -> Result<Vec<u8>, KernelError> {
        let lock = self.cache.read().await;
        if let Some(data) = lock.get(url_or_path) {
            return Ok(data.clone());
        }
        Err(KernelError::SystemError(format!(
            "Cache miss for {}",
            url_or_path
        )))
    }

    pub async fn cache_dependency(&self, url_or_path: &str, data: Vec<u8>) {
        let mut lock = self.cache.write().await;
        lock.insert(url_or_path.to_string(), data);
    }
}
