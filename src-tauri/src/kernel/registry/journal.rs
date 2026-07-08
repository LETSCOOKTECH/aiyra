use super::errors::RegistryError;
use super::types::RuntimeInfo;
use crate::kernel::universal::RuntimeId;
use async_trait::async_trait;

#[derive(Debug, Clone)]
pub enum RegistryJournalEntry {
    Registered(RuntimeInfo),
    Deregistered(RuntimeId),
    Evicted(RuntimeId),
}

#[async_trait]
pub trait RegistryJournal: Send + Sync {
    async fn append(&self, entry: RegistryJournalEntry) -> Result<(), RegistryError>;
}
