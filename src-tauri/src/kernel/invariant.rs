use crate::kernel::universal::RuntimeId;
use async_trait::async_trait;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvariantCategory {
    Architecture,
    State,
    Security,
    Resource,
    Concurrency,
    Lifecycle,
}

#[derive(Debug, Clone)]
pub struct InvariantViolation {
    pub category: InvariantCategory,
    pub description: String,
    pub severity: String,
}

#[async_trait]
pub trait InvariantRule: Send + Sync {
    fn name(&self) -> &'static str;
    fn category(&self) -> InvariantCategory;
    async fn check(&self, context: &InvariantContext) -> Result<(), InvariantViolation>;
}

// A context struct providing access to OS state for invariant checks
pub struct InvariantContext {
    pub active_universal_runtimes: Vec<RuntimeId>,
    pub memory_usage_bytes: u64,
    // Add more fields as needed for the DSL to query the OS state
}

pub struct InvariantRegistry {
    rules: Vec<Box<dyn InvariantRule>>,
}

impl Default for InvariantRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl InvariantRegistry {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn register(&mut self, rule: Box<dyn InvariantRule>) {
        self.rules.push(rule);
    }

    pub async fn verify_all(
        &self,
        context: &InvariantContext,
    ) -> Result<(), Vec<InvariantViolation>> {
        let mut violations = Vec::new();
        for rule in &self.rules {
            if let Err(violation) = rule.check(context).await {
                violations.push(violation);
            }
        }

        if violations.is_empty() {
            Ok(())
        } else {
            Err(violations)
        }
    }
}
