use crate::kernel::KernelResult;

pub type BoxedHook = Box<dyn Fn() -> KernelResult<()> + Send + Sync>;

#[derive(Default)]
pub struct LifecycleHooks {
    pub pre_capabilities: Vec<BoxedHook>,
    pub post_capabilities: Vec<BoxedHook>,
    pub pre_planner: Vec<BoxedHook>,
    pub post_planner: Vec<BoxedHook>,
    pub pre_transaction: Vec<BoxedHook>,
    pub post_transaction: Vec<BoxedHook>,
    pub pre_execution: Vec<BoxedHook>,
    pub post_execution: Vec<BoxedHook>,
    pub pre_runtime_start: Vec<BoxedHook>,
    pub post_runtime_start: Vec<BoxedHook>,
}

impl LifecycleHooks {
    pub fn new() -> Self {
        Self::default()
    }
}
