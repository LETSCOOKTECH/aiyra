use crate::agent_os::messages::AgentManifest;

/// Secures third-party agents by enforcing resource limits and permissions.
pub struct AgentSandbox {
    manifest: AgentManifest,
}

impl AgentSandbox {
    pub fn new(manifest: AgentManifest) -> Self {
        Self { manifest }
    }

    pub fn check_permission(&self, permission: &str) -> Result<(), String> {
        if self.manifest.required_permissions.iter().any(|p| p == permission) {
            Ok(())
        } else {
            Err(format!("Agent {} lacks permission: {}", self.manifest.id, permission))
        }
    }

    pub fn enforce_memory_limit(&self, current_memory_mb: u32) -> Result<(), String> {
        if current_memory_mb > self.manifest.estimated_memory_mb {
            Err(format!(
                "Agent {} exceeded memory limit: {}MB > {}MB",
                self.manifest.id, current_memory_mb, self.manifest.estimated_memory_mb
            ))
        } else {
            Ok(())
        }
    }
}
