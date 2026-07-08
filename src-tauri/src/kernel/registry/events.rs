use super::errors::RegistryError;
use super::state::RuntimeStatus;
use super::types::RuntimeInfo;
use crate::kernel::universal::RuntimeId;
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub enum RegistryEvent {
    RuntimeRegistered(RuntimeInfo),
    RuntimeDeregistered(RuntimeId),
    RuntimeEvicted(RuntimeId),
    RuntimeStatusChanged {
        id: RuntimeId,
        old_status: RuntimeStatus,
        new_status: RuntimeStatus,
    },
}

#[async_trait]
pub trait RegistryEventPublisher: Send + Sync {
    async fn publish(&self, event: RegistryEvent) -> Result<(), RegistryError>;
}
