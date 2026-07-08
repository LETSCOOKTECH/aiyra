use aiyra_core_lib::kernel::invariant::{
    InvariantCategory, InvariantContext, InvariantRegistry, InvariantRule, InvariantViolation,
};
use async_trait::async_trait;

struct MemoryThresholdRule {
    max_bytes: u64,
}

#[async_trait]
impl InvariantRule for MemoryThresholdRule {
    fn name(&self) -> &'static str {
        "MemoryThreshold"
    }

    fn category(&self) -> InvariantCategory {
        InvariantCategory::Resource
    }

    async fn check(&self, context: &InvariantContext) -> Result<(), InvariantViolation> {
        if context.memory_usage_bytes > self.max_bytes {
            Err(InvariantViolation {
                category: self.category(),
                description: format!(
                    "Memory usage {} exceeds threshold {}",
                    context.memory_usage_bytes, self.max_bytes
                ),
                severity: "FATAL".to_string(),
            })
        } else {
            Ok(())
        }
    }
}

#[tokio::test]
async fn test_invariant_validation_passes() {
    let mut registry = InvariantRegistry::new();
    registry.register(Box::new(MemoryThresholdRule { max_bytes: 1024 }));

    let context = InvariantContext {
        active_universal_runtimes: vec![],
        memory_usage_bytes: 500,
    };

    let result = registry.verify_all(&context).await;
    assert!(result.is_ok());
}

#[tokio::test]
async fn test_invariant_validation_fails() {
    let mut registry = InvariantRegistry::new();
    registry.register(Box::new(MemoryThresholdRule { max_bytes: 1024 }));

    let context = InvariantContext {
        active_universal_runtimes: vec![],
        memory_usage_bytes: 2048,
    };

    let result = registry.verify_all(&context).await;
    assert!(result.is_err());
    let violations = result.unwrap_err();
    assert_eq!(violations.len(), 1);
    assert_eq!(violations[0].category, InvariantCategory::Resource);
    assert!(violations[0].description.contains("exceeds threshold"));
}
