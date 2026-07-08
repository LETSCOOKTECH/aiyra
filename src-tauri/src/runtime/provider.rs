use async_trait::async_trait;
use std::any::Any;

use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::capability::CapabilityType;

#[async_trait]
pub trait Provider: Send + Sync {
    fn id(&self) -> &str;
    fn supports(&self, capability: &CapabilityType) -> bool;
}

pub struct CapabilityRouterService {
    // Basic dynamic routing could happen here
}

impl CapabilityRouterService {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for CapabilityRouterService {
    fn default() -> Self {
        Self::new()
    }
}

pub struct UniversalCapabilityRouter {
    base: RuntimeBase<CapabilityRouterService>,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for UniversalCapabilityRouter {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.router"))),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.capability",
            ))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for UniversalCapabilityRouter {
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.base.id.0)
    }

    fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        self.base.install(CapabilityRouterService::new());
        self.base.transition(RuntimeLifecycleState::Initialized)?;
        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn start(&mut self) -> Result<(), RuntimeError> {
        if !self.base.is_ready() {
            return Err(RuntimeError::InitializationFailed("Not ready".into()));
        }
        self.base.transition(RuntimeLifecycleState::Running)?;
        Ok(())
    }

    async fn pause(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Paused)?;
        Ok(())
    }

    async fn resume(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Running)?;
        Ok(())
    }

    async fn stop(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Stopping)?;
        self.base.transition(RuntimeLifecycleState::Stopped)?;
        Ok(())
    }

    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.base.uninstall();
        Ok(())
    }

    async fn recover(&mut self) -> Result<(), RuntimeError> {
        self.base.transition(RuntimeLifecycleState::Recovering)?;
        self.base.transition(RuntimeLifecycleState::Healthy)?;
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        self.base.build_health(std::collections::HashMap::new())
    }

    fn lifecycle_state(&self) -> RuntimeLifecycleState {
        self.base.state
    }

    fn metrics_snapshot(&self) -> std::collections::HashMap<String, f64> {
        self.base.build_metrics()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
