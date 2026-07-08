use crate::kernel::boot::capabilities::CapabilityInitialization;
use crate::kernel::boot::features::FeatureConfig;
use crate::kernel::boot::hooks::LifecycleHooks;
use crate::kernel::boot::types::{BootMode, BootReason};

pub struct BootContext {
    pub boot_id: String,
    pub reason: BootReason,
    pub mode: BootMode,
    pub features: FeatureConfig,
    pub hooks: LifecycleHooks,
    pub capabilities: CapabilityInitialization,
}

impl BootContext {
    pub fn new(reason: BootReason, mode: BootMode) -> Self {
        let boot_id = uuid::Uuid::new_v4().to_string();
        Self {
            boot_id,
            reason,
            mode,
            features: FeatureConfig::new(),
            hooks: LifecycleHooks::new(),
            capabilities: CapabilityInitialization::new(),
        }
    }
}
