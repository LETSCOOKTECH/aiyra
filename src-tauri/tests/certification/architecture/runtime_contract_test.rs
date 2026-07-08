use aiyra_core_lib::kernel::contract::{
    CertificationLevel, DependencyLevel, RuntimeContract, RuntimeDependency,
};
use aiyra_core_lib::kernel::registry::LegacyRuntimeRegistry;
use aiyra_core_lib::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use aiyra_core_lib::kernel::validation::{BootValidator, ContractValidator, DependencyValidator};
use aiyra_core_lib::kernel::KernelError;
use aiyra_core_lib::security::manifest::RuntimeManifest;
use aiyra_core_lib::security::trust::TrustLevel;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;

struct MockRuntime {
    id: RuntimeId,
    contract: RuntimeContract,
}

impl MockRuntime {
    fn new(id: &'static str, contract: RuntimeContract) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(id)),
            contract,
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
    async fn initialize(
        &mut self,
        _container: &aiyra_core_lib::kernel::container::ServiceContainer,
    ) -> Result<(), RuntimeError> {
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

#[test]
fn test_mission_critical_cannot_be_v0() {
    let mut contract = RuntimeContract::empty("CoreRuntime");
    contract.version = "0.9.9".to_string();
    contract.scorecard.level = CertificationLevel::L5MissionCritical;

    let run = MockRuntime::new("core", contract);
    let mut registry = LegacyRuntimeRegistry::new();
    registry.register(create_manifest("core"), Box::new(run));

    let validator = ContractValidator;
    let result = validator.validate(&registry);

    assert!(result.is_err());
    if let Err(KernelError::BootError(msg)) = result {
        assert!(msg.contains("claims L5 Mission Critical but is on v0.x"));
    } else {
        panic!("Expected BootError");
    }
}

#[test]
fn test_missing_required_dependency_fails() {
    let mut contract = RuntimeContract::empty("ConsumerRuntime");
    contract.dependencies.push(RuntimeDependency {
        id: "producer".to_string(),
        level: DependencyLevel::Required,
        version_req: "1.0.0".to_string(),
    });

    let run = MockRuntime::new("consumer", contract);
    let mut registry = LegacyRuntimeRegistry::new();
    registry.register(create_manifest("consumer"), Box::new(run));

    let validator = DependencyValidator;
    let result = validator.validate(&registry);

    assert!(result.is_err());
    if let Err(KernelError::BootError(msg)) = result {
        assert!(msg.contains("is missing required dependency"));
    } else {
        panic!("Expected BootError");
    }
}

#[test]
fn test_forbidden_dependency_fails() {
    let mut contract1 = RuntimeContract::empty("SafeRuntime");
    contract1
        .forbidden_dependencies
        .push("unsafe_runtime".to_string());

    let contract2 = RuntimeContract::empty("UnsafeRuntime");

    let run1 = MockRuntime::new("safe_runtime", contract1);
    let run2 = MockRuntime::new("unsafe_runtime", contract2);

    let mut registry = LegacyRuntimeRegistry::new();
    registry.register(create_manifest("safe_runtime"), Box::new(run1));
    registry.register(create_manifest("unsafe_runtime"), Box::new(run2));

    let validator = DependencyValidator;
    let result = validator.validate(&registry);

    assert!(result.is_err());
    if let Err(KernelError::BootError(msg)) = result {
        assert!(msg.contains("has forbidden dependency active"));
    } else {
        panic!("Expected BootError");
    }
}
