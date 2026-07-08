use crate::intelligence::research::views::{CapabilityGraph, PlanningView};
use crate::runtime::object::query::{QueryAST, QueryService};
use std::sync::Arc;

pub struct ProjectionRuntime {
    query_service: Arc<QueryService>,
}

impl ProjectionRuntime {
    pub fn new(query_service: Arc<QueryService>) -> Self {
        Self { query_service }
    }

    pub async fn build_planning_projection(&self) -> Result<PlanningView, String> {
        let mut view = PlanningView::empty();

        // In a complete implementation we'd extract this dynamically using QueryAST.
        // E.g., `QueryAST::MatchNode { node_type: "Module" }` to find root modules.

        let modules_ast = QueryAST::MatchNode {
            node_type: "Module".to_string(),
        };
        let modules = self
            .query_service
            .execute_query(modules_ast)
            .await
            .unwrap_or_default();
        view.root_modules = modules
            .into_iter()
            .map(|o| o.metadata.tags.iter().next().cloned().unwrap_or_default())
            .collect();

        view.capabilities = CapabilityGraph {
            can_compile_rust: true,
            can_compile_node: true,
            can_create_commit: true,
            can_read_filesystem: true,
            can_write_filesystem: true,
            can_access_network: true,
            can_run_docker: false,
        };

        Ok(view)
    }
}
