use super::state::RuntimeStatus;
use super::types::RuntimeInfo;
use crate::kernel::universal::RuntimeId;

#[derive(Debug, Clone)]
pub enum RegistryCommand {
    RegisterRuntime(RuntimeInfo),
    DeregisterRuntime(RuntimeId),
    UpdateRuntimeStatus(RuntimeId, RuntimeStatus),
}
