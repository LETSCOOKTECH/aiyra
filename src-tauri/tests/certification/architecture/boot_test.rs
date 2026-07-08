use aiyra_core_lib::kernel::contract::{DependencyLevel, RuntimeContract, RuntimeDependency};
use aiyra_core_lib::kernel::registry::LegacyRuntimeRegistry;
use aiyra_core_lib::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use aiyra_core_lib::kernel::validation::{BootValidator, DependencyValidator};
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
fn test_circular_dependency_fails_boot() {
    let mut contract_a = RuntimeContract::empty("A");
    contract_a.dependencies.push(RuntimeDependency {
        id: "b".to_string(),
        level: DependencyLevel::Required,
        version_req: "1.0.0".to_string(),
    });

    let mut contract_b = RuntimeContract::empty("B");
    contract_b.dependencies.push(RuntimeDependency {
        id: "c".to_string(),
        level: DependencyLevel::Required,
        version_req: "1.0.0".to_string(),
    });

    let mut contract_c = RuntimeContract::empty("C");
    contract_c.dependencies.push(RuntimeDependency {
        id: "a".to_string(),
        level: DependencyLevel::Required,
        version_req: "1.0.0".to_string(),
    });

    let run_a = MockRuntime::new("a", contract_a);
    let run_b = MockRuntime::new("b", contract_b);
    let run_c = MockRuntime::new("c", contract_c);

    let mut registry = LegacyRuntimeRegistry::new();
    registry.register(create_manifest("a"), Box::new(run_a));
    registry.register(create_manifest("b"), Box::new(run_b));
    registry.register(create_manifest("c"), Box::new(run_c));

    let validator = DependencyValidator;
    let result = validator.validate(&registry);

    assert!(result.is_err());
    if let Err(KernelError::BootError(msg)) = result {
        assert!(msg.contains("Circular dependency detected"));
    } else {
        panic!("Expected BootError with Circular dependency");
    }
}
