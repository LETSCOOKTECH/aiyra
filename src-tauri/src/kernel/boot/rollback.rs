use crate::kernel::KernelResult;
use uuid::Uuid;

pub struct BootRollbackEngine {}

impl BootRollbackEngine {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn execute_rollback(&self, _tx_id: Uuid) -> KernelResult<()> {
        // execute saga compensations
        Ok(())
    }
}
