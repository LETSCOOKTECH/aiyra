use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::agent_os::messages::AgentManifest;
use crate::kernel::universal::RuntimeId;
use crate::kernel::contract::RuntimeContract;
use std::borrow::Cow;
use async_trait::async_trait;

/// Universal Agent Runtime - Every agent inherits this runtime base.
pub struct UniversalAgentRuntime<T> {
    base: RuntimeBase<T>,
    manifest: AgentManifest,
}

impl<T: Send + Sync + 'static> UniversalAgentRuntime<T> {
    pub fn new(id: &str, manifest: AgentManifest) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(Cow::Owned(id.to_string()))),
            manifest,
        }
    }

    pub async fn initialize(&mut self, engine: T) -> Result<(), String> {
        self.base.install(engine);
        self.base.transition(RuntimeLifecycleState::Initialized).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub async fn start(&mut self) -> Result<(), String> {
        if self.base.is_ready() {
            self.base.transition(RuntimeLifecycleState::Running).map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Agent not initialized".into())
        }
    }

    pub async fn stop(&mut self) -> Result<(), String> {
        let _ = self.base.transition(RuntimeLifecycleState::Stopping);
        self.base.transition(RuntimeLifecycleState::Stopped).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn manifest(&self) -> &AgentManifest {
        &self.manifest
    }
}
