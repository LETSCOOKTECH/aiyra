use crate::kernel::registry::legacy::LegacyRuntimeRegistry;
use crate::kernel::universal::RuntimeId;
use crate::kernel::BootReport;

pub struct BootPipeline {}

impl BootPipeline {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn execute(
        &mut self,
        _runtimes: &mut LegacyRuntimeRegistry,
        _order: &[RuntimeId],
    ) -> BootReport {
        let mut report = BootReport::default();
        report.success = true;
        report
    }
}
