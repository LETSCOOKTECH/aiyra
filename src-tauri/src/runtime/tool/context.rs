use crate::runtime::budget::BudgetManager;
use crate::runtime::config::Configuration;
use crate::runtime::event_stream::EventStream;
use crate::runtime::tool::permission::PermissionScope;
use std::path::PathBuf;
use std::sync::Arc;
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone)]
pub enum ExecutionMode {
    DryRun,
    Execute,
}

/// ToolContext acts as the singular proxy between isolated tools and the AIYRA runtime.
#[derive(Clone)]
pub struct ToolContext {
    // Core Identifiers
    pub workspace_id: String,
    pub current_goal_id: String,
    pub current_task_id: String,

    // Ephemeral Storage for this specific tool execution
    pub temp_dir: PathBuf,

    // Execution parameters
    pub execution_mode: ExecutionMode,
    pub cancellation_token: CancellationToken,

    // UniversalRuntime References
    pub runtime_config: Arc<Configuration>,
    pub event_stream: EventStream,

    // FUTURE UniversalRuntimeS (Planned per RFC)
    pub permission_scope: PermissionScope,
    pub budget_manager: Arc<BudgetManager>,
    // pub trace_handle: TraceHandle,
    // pub artifact_manager: Arc<ArtifactManager>,
    // pub model_router: Arc<ModelRouter>,
}

impl ToolContext {
    pub fn check_cancellation(&self) -> Result<(), crate::runtime::error::AiyraError> {
        if self.cancellation_token.is_cancelled() {
            return Err(crate::runtime::error::AiyraError::System(
                "Task was cancelled".to_string(),
            ));
        }
        Ok(())
    }
}
