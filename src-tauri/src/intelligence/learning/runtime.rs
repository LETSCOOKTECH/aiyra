use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::RuntimeId;

pub struct LearningEngine {}

pub struct LearningRuntime {
    pub base: RuntimeBase<LearningEngine>,
}

impl LearningRuntime {
    pub fn new(id: &'static str) -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(std::borrow::Cow::Borrowed(id))),
        }
    }
}
