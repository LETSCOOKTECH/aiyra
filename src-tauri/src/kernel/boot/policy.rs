use crate::kernel::KernelError;
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootMode {
    Production,
    SafeMode,
    Development,
    Headless,
}

pub struct BootPolicyEngine {
    mode: BootMode,
    restricted_runtimes: HashSet<String>,
}

impl Default for BootPolicyEngine {
    fn default() -> Self {
        Self::new(BootMode::Production)
    }
}

impl BootPolicyEngine {
    pub fn new(mode: BootMode) -> Self {
        Self {
            mode,
            restricted_runtimes: HashSet::new(),
        }
    }

    pub fn evaluate_manifest(
        &self,
        manifest: &crate::kernel::boot::manifest::BootManifest,
    ) -> Result<(), KernelError> {
        if self.mode == BootMode::SafeMode {
            if manifest.security_classification
                == crate::kernel::boot::manifest::SecurityClassification::Public
            {
                // Example policy: Public runtimes are not allowed in SafeMode
                return Err(KernelError::SecurityError(format!(
                    "Runtime {} is prohibited in SafeMode due to Public security classification",
                    manifest.runtime_id
                )));
            }
        }

        if self.mode == BootMode::Headless && manifest.hardware_requirements.gpu_features.len() > 0
        {
            return Err(KernelError::SystemError(format!(
                "Runtime {} requires GPU features but boot mode is Headless",
                manifest.runtime_id
            )));
        }

        Ok(())
    }
}
