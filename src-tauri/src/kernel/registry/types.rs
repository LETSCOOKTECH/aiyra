use crate::kernel::universal::RuntimeId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeInfo {
    pub id: RuntimeId,
    // Add metadata/capabilities fields as necessary per spec
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegistryConfig {
    pub heartbeat_timeout_ms: u64,
    pub eviction_grace_period_ms: u64,
    pub max_active_runtimes: usize,
    pub cleanup_interval_ms: u64,
}

impl Default for RegistryConfig {
    fn default() -> Self {
        Self {
            heartbeat_timeout_ms: 5000,
            eviction_grace_period_ms: 10000,
            max_active_runtimes: 1024,
            cleanup_interval_ms: 1000,
        }
    }
}
