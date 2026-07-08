use super::state::RuntimeStatus;
use crate::kernel::universal::RuntimeId;

#[derive(Debug, Clone)]
pub struct RuntimeFilter {
    pub status: Option<RuntimeStatus>,
}

#[derive(Debug, Clone)]
pub enum RegistryQuery {
    GetRuntime(RuntimeId),
    ListRuntimes(RuntimeFilter),
}
