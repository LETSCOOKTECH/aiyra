use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::config::ConfigurationService;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeManifest {
    pub engine_version: String,
    pub api_version: String,
    pub schema_version: u32,
    pub contract_version: String,
    pub workspace_version: u32,
    pub minimum_supported_version: String,
    pub minimum_platform: String,
    pub maximum_platform: Option<String>,
    pub dependencies: Vec<String>,
    pub optional_dependencies: Vec<String>,
    pub build_channel: String,
    pub migration_required: bool,
}

impl Default for RuntimeManifest {
    fn default() -> Self {
        Self {
            engine_version: "1.0.0".to_string(),
            api_version: "1.0".to_string(),
            schema_version: 1,
            contract_version: "1.0".to_string(),
            workspace_version: 1,
            minimum_supported_version: "1.0.0".to_string(),
            minimum_platform: "1.0.0".to_string(),
            maximum_platform: None,
            dependencies: vec![],
            optional_dependencies: vec![],
            build_channel: "stable".to_string(),
            migration_required: false,
        }
    }
}

use std::path::PathBuf;

pub struct ManifestService {
    manifest: RwLock<RuntimeManifest>,
    path: PathBuf,
}

impl ManifestService {
    pub async fn get(&self) -> RuntimeManifest {
        self.manifest.read().await.clone()
    }

    pub async fn update(&self, new_manifest: RuntimeManifest) -> Result<(), String> {
        let mut manifest_guard = self.manifest.write().await;
        *manifest_guard = new_manifest.clone();

        let toml_str = toml::to_string(&new_manifest).map_err(|e| e.to_string())?;

        let mut tmp_path = self.path.clone();
        tmp_path.set_extension("tmp");

        // Write to tmp, sync, and rename for atomic durability
        let mut temp_file = std::fs::File::create(&tmp_path).map_err(|e| e.to_string())?;
        use std::io::Write;
        temp_file
            .write_all(toml_str.as_bytes())
            .map_err(|e| e.to_string())?;
        temp_file.sync_all().map_err(|e| e.to_string())?;

        std::fs::rename(&tmp_path, &self.path).map_err(|e| e.to_string())?;

        Ok(())
    }
}

pub struct ManifestRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ManifestRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.manifest")),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed(
                "aiyra.core.configuration",
            ))],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ManifestRuntime {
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
        let config_service = container
            .resolve::<ConfigurationService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let manifest_path = config_service.paths().manifest();

        let manifest = if manifest_path.exists() {
            let content = std::fs::read_to_string(&manifest_path).unwrap_or_default();
            toml::from_str::<RuntimeManifest>(&content)
                .unwrap_or_else(|_| RuntimeManifest::default())
        } else {
            let default_manifest = RuntimeManifest::default();
            if let Ok(toml_str) = toml::to_string(&default_manifest) {
                std::fs::write(&manifest_path, toml_str).ok();
            }
            default_manifest
        };

        let service = Arc::new(ManifestService {
            manifest: RwLock::new(manifest),
            path: manifest_path,
        });

        container
            .register(ServiceScope::Singleton, "ManifestService", service)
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
        metrics.insert("manifest_status".to_string(), "loaded".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
