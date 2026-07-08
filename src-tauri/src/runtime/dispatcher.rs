use std::sync::Arc;
use async_trait::async_trait;
use crate::kernel::universal::RuntimeId;

#[derive(Debug, Clone)]
pub struct CommandContext {
    pub user_id: String,
    pub command_name: String,
    pub payload: Vec<u8>,
}

#[derive(Debug)]
pub enum DispatchError {
    Syntax(String),
    Auth(String),
    Capability(String),
    Resource(String),
    Business(String),
}

#[async_trait]
pub trait CommandValidator: Send + Sync {
    async fn validate(&self, ctx: &CommandContext) -> Result<(), DispatchError>;
}

pub struct SyntaxValidator;
#[async_trait]
impl CommandValidator for SyntaxValidator {
    async fn validate(&self, _ctx: &CommandContext) -> Result<(), DispatchError> { Ok(()) }
}

pub struct AuthValidator;
#[async_trait]
impl CommandValidator for AuthValidator {
    async fn validate(&self, _ctx: &CommandContext) -> Result<(), DispatchError> { Ok(()) }
}

pub struct CapabilityValidator;
#[async_trait]
impl CommandValidator for CapabilityValidator {
    async fn validate(&self, _ctx: &CommandContext) -> Result<(), DispatchError> { Ok(()) }
}

pub struct ResourceValidator;
#[async_trait]
impl CommandValidator for ResourceValidator {
    async fn validate(&self, _ctx: &CommandContext) -> Result<(), DispatchError> { Ok(()) }
}

pub struct BusinessValidator;
#[async_trait]
impl CommandValidator for BusinessValidator {
    async fn validate(&self, _ctx: &CommandContext) -> Result<(), DispatchError> { Ok(()) }
}

pub struct CommandDispatcher {
    validators: Vec<Arc<dyn CommandValidator>>,
}

impl CommandDispatcher {
    pub fn new() -> Self {
        Self {
            validators: vec![
                Arc::new(SyntaxValidator),
                Arc::new(AuthValidator),
                Arc::new(CapabilityValidator),
                Arc::new(ResourceValidator),
                Arc::new(BusinessValidator),
            ],
        }
    }

    pub async fn dispatch(&self, ctx: CommandContext) -> Result<(), DispatchError> {
        // Run validation pipeline
        for validator in &self.validators {
            validator.validate(&ctx).await?;
        }
        
        // Next: Write to Journal -> Execute Reducer -> Update Projection
        // (This aligns with Phase 9 architectural rules)
        
        Ok(())
    }
}
