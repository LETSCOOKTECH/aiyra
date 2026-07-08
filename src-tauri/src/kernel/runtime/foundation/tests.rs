use super::metadata::{
    CapabilityDeclarations, ConfigurationSchema, DependencyDeclarations, RuntimeManifest,
    RuntimeMetadata, SemanticVersion, RuntimeClass
};
use super::lifecycle::{LifecycleState, TransitionReason};
use super::identity::RuntimeIdentity;
use std::collections::HashMap;

#[test]
fn test_semantic_version() {
    let v1 = SemanticVersion {
        major: 1,
        minor: 0,
        patch: 0,
        prerelease: None,
        build: None,
    };
    assert_eq!(v1.major, 1);
}

#[test]
fn test_manifest_validation() {
    let _manifest = RuntimeManifest {
        runtime_class: RuntimeClass::Service,
        api_version: SemanticVersion { major: 1, minor: 0, patch: 0, prerelease: None, build: None },
        min_kernel_version: SemanticVersion { major: 1, minor: 0, patch: 0, prerelease: None, build: None },
        max_kernel_version: None,
        platform_support: vec!["windows".to_string()],
        os_support: vec!["windows".to_string()],
        architecture: vec!["x86_64".to_string()],
        capabilities: CapabilityDeclarations {
            declared: vec![],
        },
        dependencies: DependencyDeclarations {
            required: HashMap::new(),
            optional: HashMap::new(),
        },
    };
    // Future parsing/validation rules would be tested here
}

#[test]
fn test_lifecycle_transitions() {
    let created = LifecycleState::Created;
    let discovered = LifecycleState::Discovered;
    
    assert!(created.can_transition_to(&discovered, None));
    assert!(!discovered.can_transition_to(&created, None));
    
    let running = LifecycleState::Running;
    let stopping = LifecycleState::Stopping;
    
    assert!(running.can_transition_to(&stopping, Some(TransitionReason::NormalExecution)));
}
