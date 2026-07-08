use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::RuntimeId;

pub struct CodeEngine {}

pub struct CodeRuntime {
    pub base: RuntimeBase<CodeEngine>,
}

impl CodeRuntime {
    pub fn new(id: &'static str) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(id))),
        }
    }
}
