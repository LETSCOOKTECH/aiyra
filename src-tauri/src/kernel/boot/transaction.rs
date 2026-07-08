use super::rollback::BootRollbackEngine;
use crate::kernel::KernelResult;
use std::sync::Arc;
use uuid::Uuid;

pub struct BootTransactionManager {
    rollback: Arc<BootRollbackEngine>,
}

impl BootTransactionManager {
    pub fn new(rollback: Arc<BootRollbackEngine>) -> Self {
        Self { rollback }
    }

    pub async fn begin(&self, _runtime: &str) -> Uuid {
        Uuid::new_v4()
    }

    pub async fn prepare(&self, _tx_id: Uuid) -> KernelResult<()> {
        Ok(())
    }

    pub async fn commit(&self, _tx_id: Uuid) -> KernelResult<()> {
        Ok(())
    }

    pub async fn rollback(&self, tx_id: Uuid) -> KernelResult<()> {
        self.rollback.execute_rollback(tx_id).await
    }
}
