use crate::kernel::contract::DependencyLevel;
use crate::kernel::universal::RuntimeId;
use crate::kernel::KernelError;

pub trait BootValidator: Send + Sync {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError>;
}

pub struct ContractValidator;
impl BootValidator for ContractValidator {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        for runtime in runtimes.iter_runtimes().map(|(_, r)| r) {
            let contract = runtime.contract();
            if contract.version.starts_with("0.")
                && contract.scorecard.level
                    == crate::kernel::contract::CertificationLevel::L5MissionCritical
            {
                return Err(KernelError::BootError(format!(
                    "Runtime {} claims L5 Mission Critical but is on v0.x",
                    contract.name
                )));
            }
        }
        Ok(())
    }
}

pub struct ScorecardValidator;
impl BootValidator for ScorecardValidator {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        for runtime in runtimes.iter_runtimes().map(|(_, r)| r) {
            let contract = runtime.contract();
            // If runtime intends to run in production, it MUST be at least L3
            if contract
                .build_modes
                .contains(&crate::kernel::contract::BuildMode::Production)
                && contract.scorecard.level
                    < crate::kernel::contract::CertificationLevel::L3ProductionReady
            {
                return Err(KernelError::BootError(format!(
                    "Runtime {} is not certified for Production (Current Level: {:?})",
                    contract.name, contract.scorecard.level
                )));
            }
        }
        Ok(())
    }
}

pub struct DependencyValidator;
impl BootValidator for DependencyValidator {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        for runtime in runtimes.iter_runtimes().map(|(_, r)| r) {
            let contract = runtime.contract();
            for dep in &contract.dependencies {
                let dep_id = RuntimeId(std::borrow::Cow::Owned(dep.id.clone()));
                if !runtimes.contains_key(&dep_id) && dep.level == DependencyLevel::Required {
                    return Err(KernelError::BootError(format!(
                        "Runtime {} is missing required dependency: {}",
                        contract.name, dep.id
                    )));
                }
            }
            for forbidden in &contract.forbidden_dependencies {
                let f_id = RuntimeId(std::borrow::Cow::Owned(forbidden.clone()));
                if runtimes.contains_key(&f_id) {
                    return Err(KernelError::BootError(format!(
                        "Runtime {} has forbidden dependency active: {}",
                        contract.name, forbidden
                    )));
                }
            }
        }
        // Circular Dependency Check using DFS
        let mut visited = std::collections::HashSet::new();
        let mut recursion_stack = std::collections::HashSet::new();

        fn has_cycle(
            node: &RuntimeId,
            runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
            visited: &mut std::collections::HashSet<RuntimeId>,
            recursion_stack: &mut std::collections::HashSet<RuntimeId>,
        ) -> bool {
            visited.insert(node.clone());
            recursion_stack.insert(node.clone());

            if let Some(runtime) = runtimes.get_runtime(node) {
                let contract = runtime.contract();
                for dep in &contract.dependencies {
                    let dep_id = RuntimeId(std::borrow::Cow::Owned(dep.id.clone()));
                    if runtimes.contains_key(&dep_id) {
                        if !visited.contains(&dep_id) {
                            if has_cycle(&dep_id, runtimes, visited, recursion_stack) {
                                return true;
                            }
                        } else if recursion_stack.contains(&dep_id) {
                            return true;
                        }
                    }
                }
            }
            recursion_stack.remove(node);
            false
        }

        for id in runtimes.keys() {
            if !visited.contains(id) && has_cycle(id, runtimes, &mut visited, &mut recursion_stack)
            {
                return Err(KernelError::BootError(
                    "Circular dependency detected in runtime graph".to_string(),
                ));
            }
        }

        Ok(())
    }
}

pub struct CompatibilityValidator;
impl BootValidator for CompatibilityValidator {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        for runtime in runtimes.iter_runtimes().map(|(_, r)| r) {
            let contract = runtime.contract();
            // Just basic validation, later this will check cross-runtime compatibility
            if contract
                .build_modes
                .contains(&crate::kernel::contract::BuildMode::Simulation)
            {
                // Ensure other constraints are satisfied for simulation
            }
        }
        Ok(())
    }
}

pub struct CapabilityValidator;
impl BootValidator for CapabilityValidator {
    fn validate(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        // Collect all capabilities
        let mut provided_capabilities = std::collections::HashSet::new();

        for runtime in runtimes.iter_runtimes().map(|(_, r)| r) {
            let contract = runtime.contract();
            for cap in &contract.capabilities {
                provided_capabilities.insert(cap.clone());
            }
        }

        Ok(())
    }
}

pub struct BootPipeline {
    validators: Vec<Box<dyn BootValidator>>,
}

impl Default for BootPipeline {
    fn default() -> Self {
        Self::new()
    }
}

impl BootPipeline {
    pub fn new() -> Self {
        Self {
            validators: vec![
                Box::new(ContractValidator),
                Box::new(ScorecardValidator),
                Box::new(DependencyValidator),
                Box::new(CompatibilityValidator),
                Box::new(CapabilityValidator),
            ],
        }
    }

    pub fn execute(
        &self,
        runtimes: &crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    ) -> Result<(), KernelError> {
        for validator in &self.validators {
            validator.validate(runtimes)?;
        }
        Ok(())
    }
}
