use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::RuntimeId;

pub struct MemoryEngine {}

pub struct MemoryRuntime {
    pub base: RuntimeBase<MemoryEngine>,
}

impl MemoryRuntime {
    pub fn new(id: &'static str) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(id))),
        }
    }
}
