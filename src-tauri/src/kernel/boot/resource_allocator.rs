use crate::kernel::boot::manifest::ResourceBudget;
use crate::kernel::KernelResult;

pub struct ResourceAllocator {
    total_memory_bytes: u64,
    allocated_memory_bytes: u64,
}

impl ResourceAllocator {
    pub fn new() -> Self {
        Self {
            total_memory_bytes: 4 * 1024 * 1024 * 1024, // 4GB max
            allocated_memory_bytes: 0,
        }
    }

    pub fn try_allocate(&mut self, budget: &ResourceBudget) -> KernelResult<()> {
        let requested = budget.memory_mb as u64 * 1024 * 1024;
        if self.allocated_memory_bytes + requested > self.total_memory_bytes {
            return Err(crate::kernel::KernelError::SystemError(
                "Out of memory budget".into(),
            ));
        }
        self.allocated_memory_bytes += requested;
        Ok(())
    }
}
