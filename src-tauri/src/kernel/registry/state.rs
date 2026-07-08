use super::types::RuntimeInfo;
use crate::kernel::universal::RuntimeId;
use std::collections::HashMap;

use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeStatus {
    Booting,
    Active,
    Stale,
    Evicted,
    Dead,
}

#[derive(Debug, Clone)]
pub struct RuntimeState {
    pub info: RuntimeInfo,
    pub status: RuntimeStatus,
    pub last_heartbeat: SystemTime,
}

#[derive(Debug, Clone)]
pub struct RegistrySnapshot {
    pub entries: HashMap<RuntimeId, RuntimeState>,
    pub timestamp: SystemTime,
}
