pub mod context;
pub mod permission;
pub mod registry;

use self::context::ToolContext;
use crate::runtime::error::AiyraError;
use async_trait::async_trait;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum ToolCategory {
    System,
    Filesystem,
    Terminal,
    Network,
    Browser,
    Ai,
    Custom,
}

#[derive(Debug, Clone)]
pub enum HealthStatus {
    Healthy,
    Degraded(String),
    Failed(String),
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn version(&self) -> &'static str;
    fn category(&self) -> ToolCategory;

    // Metadata for discoverability/marketplace
    fn display_name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn required_dependencies(&self) -> Vec<&'static str>;

    fn timeout(&self) -> Duration;
    fn supports_cancellation(&self) -> bool;

    async fn validate(&self, input: &Value) -> Result<(), AiyraError>;
    async fn execute(&self, ctx: ToolContext, input: Value) -> Result<Value, AiyraError>;
    async fn cleanup(&self, ctx: ToolContext) -> Result<(), AiyraError>;
    fn health_check(&self) -> HealthStatus;
}
