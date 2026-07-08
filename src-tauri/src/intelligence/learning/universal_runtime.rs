use crate::kernel::container::ServiceContainer;
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use async_trait::async_trait;
use std::any::Any;

pub struct UniversalLearningRuntime {
    id: RuntimeId,
}

impl RuntimeFactory for UniversalLearningRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.intelligence.learning")),
        }
    }
}

#[async_trait]
impl UniversalRuntime for UniversalLearningRuntime {
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.id.0)
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        &[]
    }

    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(Default::default())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}
