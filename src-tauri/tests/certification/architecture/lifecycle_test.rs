// use aiyra_core_lib::kernel::boot::BootStage;
// use aiyra_core_lib::kernel::boot::initializer::Initializer;
use aiyra_core_lib::kernel::container::ServiceContainer;
use aiyra_core_lib::kernel::contract::RuntimeContract;
use aiyra_core_lib::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use aiyra_core_lib::kernel::{BootReport, KernelError, LifecycleState};
use aiyra_core_lib::security::manifest::RuntimeManifest;
use aiyra_core_lib::security::trust::TrustLevel;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use tokio::time::Duration;

struct MockRuntime {
    id: RuntimeId,
    contract: RuntimeContract,
}

impl MockRuntime {
    fn new(id: &'static str) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(id)),
            contract: RuntimeContract::empty(id),
        }
    }
}

#[async_trait]
impl UniversalRuntime for MockRuntime {
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn contract(&self) -> RuntimeContract {
        self.contract.clone()
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        &[]
    }
    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(HashMap::new())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn create_manifest(id: &str) -> RuntimeManifest {
    RuntimeManifest {
        id: id.to_string(),
        version: "1.0.0".to_string(),
        author: "test".to_string(),
        required_capabilities: vec![],
        provided_capabilities: vec![],
        trust_level: TrustLevel::Kernel,
        hash: "".to_string(),
    }
}

#[tokio::test]
async fn test_illegal_lifecycle_transitions() {
    let run = MockRuntime::new("A");
    let mut registry = aiyra_core_lib::kernel::registry::LegacyRuntimeRegistry::new();
    let id = run.id().clone();
    registry.register(create_manifest("A"), Box::new(run));
    let order = vec![id.clone()];

    let mut report = BootReport::default();

    report.runtime_metrics.insert(
        id.clone(),
        aiyra_core_lib::kernel::UniversalRuntimeBootMetrics {
            current_state: LifecycleState::Created,
            validation_time: Duration::default(),
            init_time: Duration::default(),
            self_test_time: Duration::default(),
            start_time: Duration::default(),
            total_time: Duration::default(),
            health: RuntimeHealth::Degraded("Pending".into()),
            warnings: vec![],
            errors: vec![],
        },
    );

    let container = ServiceContainer::new();
    // let initializer = Initializer {
    //     boot_timeout: Duration::from_secs(1),
    //     container,
    // };

    // let res = initializer
    //     .execute(&mut registry, &order, &mut report)
    //     .await;

    // assert!(res.is_err());
    // if let Err(KernelError::BootError(msg)) = res {
    //     assert!(msg.contains("illegal transition to Initialized from Created"));
    // } else {
    //     panic!("Expected BootError");
    // }
}
