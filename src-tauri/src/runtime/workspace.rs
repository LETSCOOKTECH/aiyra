use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceManifest {
    pub id: String,
    pub owner: String,
    pub permissions: Vec<String>,
    pub default_model: String,
    pub budget: u32,
    pub tool_settings: std::collections::HashMap<String, String>,
}

impl Default for WorkspaceManifest {
    fn default() -> Self {
        Self {
            id: crate::runtime::types::WorkspaceId::new().to_string(),
            owner: "local".to_string(),
            permissions: vec![],
            default_model: "claude-3-5-sonnet".to_string(),
            budget: 100,
            tool_settings: std::collections::HashMap::new(),
        }
    }
}

pub struct WorkspaceService {
    active_workspace: RwLock<Option<WorkspaceManifest>>,
}

impl WorkspaceService {
    pub async fn load_workspace(&self, path: &Path) -> Result<WorkspaceManifest, String> {
        // Ensure path traversal prevention
        let resolved_root = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let aiyra_dir = resolved_root.join(".aiyra");
        let manifest_path = aiyra_dir.join("workspace.toml");

        let manifest = if manifest_path.exists() {
            let content = std::fs::read_to_string(&manifest_path).map_err(|e| e.to_string())?;
            toml::from_str(&content).map_err(|e| e.to_string())?
        } else {
            let default_manifest = WorkspaceManifest::default();
            std::fs::create_dir_all(&aiyra_dir).ok();
            std::fs::write(&manifest_path, toml::to_string(&default_manifest).unwrap()).ok();
            default_manifest
        };

        // Enforce standard OS directory structures
        std::fs::create_dir_all(aiyra_dir.join("plans")).ok();
        std::fs::create_dir_all(aiyra_dir.join("artifacts")).ok();
        std::fs::create_dir_all(aiyra_dir.join("temp")).ok();
        std::fs::create_dir_all(aiyra_dir.join("deliverables")).ok();
        std::fs::create_dir_all(aiyra_dir.join("src")).ok();

        *self.active_workspace.write().await = Some(manifest.clone());
        Ok(manifest)
    }

    pub async fn current(&self) -> Option<WorkspaceManifest> {
        self.active_workspace.read().await.clone()
    }

    pub fn resolve_safe_path(
        root: &Path,
        namespace: &str,
        relative: &str,
    ) -> Result<PathBuf, String> {
        let relative_path = PathBuf::from(relative);
        if relative_path.is_absolute() {
            return Err("Absolute paths are not allowed in workspace".to_string());
        }

        for component in relative_path.components() {
            if component == std::path::Component::ParentDir {
                return Err("Path traversal '..' is not allowed".to_string());
            }
        }

        // Validate the namespace (sandbox enforcement)
        let allowed_namespaces = ["plans", "artifacts", "temp", "deliverables", "src"];
        if !allowed_namespaces.contains(&namespace) {
            return Err(format!(
                "Invalid workspace namespace: {}. Must be one of {:?}",
                namespace, allowed_namespaces
            ));
        }

        Ok(root.join(".aiyra").join(namespace).join(relative_path))
    }
}

pub struct WorkspaceRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for WorkspaceRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.workspace")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.policy")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for WorkspaceRuntime {
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.id.0)
    }
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let service = Arc::new(WorkspaceService {
            active_workspace: RwLock::new(None),
        });

        container
            .register(ServiceScope::Singleton, "WorkspaceService", service)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;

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
        let mut metrics = std::collections::HashMap::new();
        metrics.insert("active_workspaces".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
