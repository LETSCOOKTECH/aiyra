use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionLevel {
    Safe,
    Elevated,
    Dangerous,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PermissionScope {
    pub tool_id: String,
    pub resource: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApprovalStatus {
    Pending,
    SessionApproved,
    WorkspaceApproved,
    Denied,
}

#[derive(Clone)]
pub struct PermissionEngine {
    // In-memory cache of approvals. WorkspaceApproved ones are loaded from SQLite on boot/workspace-open.
    approvals: Arc<RwLock<HashMap<PermissionScope, ApprovalStatus>>>,
}

impl Default for PermissionEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl PermissionEngine {
    pub fn new() -> Self {
        Self {
            approvals: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn check(&self, scope: &PermissionScope, level: &PermissionLevel) -> ApprovalStatus {
        if *level == PermissionLevel::Safe {
            return ApprovalStatus::SessionApproved;
        }

        let lock = self.approvals.read().await;
        if let Some(status) = lock.get(scope) {
            return status.clone();
        }

        ApprovalStatus::Pending
    }

    pub async fn approve(&self, scope: PermissionScope, status: ApprovalStatus) {
        let mut lock = self.approvals.write().await;
        lock.insert(scope, status);
        // TODO: If WorkspaceApproved, persist to SQLite.
    }

    pub async fn revoke(&self, scope: &PermissionScope) {
        let mut lock = self.approvals.write().await;
        lock.remove(scope);
        // TODO: If WorkspaceApproved, remove from SQLite.
    }
}
