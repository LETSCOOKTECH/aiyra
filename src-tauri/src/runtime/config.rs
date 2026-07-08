use async_trait::async_trait;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};

#[derive(Debug, Clone)]
pub struct AiyraPaths {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub log_dir: PathBuf,
    pub workspace_dir: PathBuf,
}

impl AiyraPaths {
    pub fn default_paths() -> Result<Self, RuntimeError> {
        let (config_dir, data_dir, cache_dir) = if let Ok(test_root) =
            std::env::var("AIYRA_TEST_ROOT")
        {
            let root = PathBuf::from(test_root);
            (root.join("config"), root.join("data"), root.join("cache"))
        } else {
            let proj_dirs = ProjectDirs::from("com", "aiyra", "core").ok_or_else(|| {
                RuntimeError::InitializationFailed("Could not determine user directories".into())
            })?;
            (
                proj_dirs.config_dir().to_path_buf(),
                proj_dirs.data_local_dir().to_path_buf(),
                proj_dirs.cache_dir().to_path_buf(),
            )
        };
        let log_dir = data_dir.join("logs");
        let workspace_dir = data_dir.join("workspaces");

        std::fs::create_dir_all(&config_dir).ok();
        std::fs::create_dir_all(&data_dir).ok();
        std::fs::create_dir_all(&cache_dir).ok();
        std::fs::create_dir_all(&log_dir).ok();
        std::fs::create_dir_all(&workspace_dir).ok();

        Ok(Self {
            config_dir,
            data_dir,
            cache_dir,
            log_dir,
            workspace_dir,
        })
    }

    pub fn database(&self) -> PathBuf {
        self.data_dir.join("aiyra.db")
    }

    pub fn manifest(&self) -> PathBuf {
        self.config_dir.join("runtime_manifest.toml")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Configuration {
    pub boot_timeout_ms: u64,
    pub default_model: String,
    pub reasoning_model: String,
}

impl Default for Configuration {
    fn default() -> Self {
        Self {
            boot_timeout_ms: 30000,
            default_model: "claude-3-5-sonnet-latest".to_string(),
            reasoning_model: "deepseek-r1".to_string(),
        }
    }
}

impl Configuration {
    pub fn merge(&mut self, other: &Configuration) {
        // Very basic merge, but in a real app this would use serde or a macro
        self.boot_timeout_ms = other.boot_timeout_ms;
        if !other.default_model.is_empty() {
            self.default_model = other.default_model.clone();
        }
        if !other.reasoning_model.is_empty() {
            self.reasoning_model = other.reasoning_model.clone();
        }
    }
}

pub struct ConfigurationService {
    paths: AiyraPaths,
    config: RwLock<Configuration>,
}

impl ConfigurationService {
    pub fn paths(&self) -> &AiyraPaths {
        &self.paths
    }

    pub async fn get(&self) -> Configuration {
        self.config.read().await.clone()
    }

    pub async fn apply_workspace_config(&self, workspace_path: &std::path::Path) {
        let ws_config_path = workspace_path.join(".aiyra").join("config.toml");
        if let Ok(content) = std::fs::read_to_string(&ws_config_path) {
            if let Ok(ws_config) = toml::from_str::<Configuration>(&content) {
                let mut guard = self.config.write().await;
                guard.merge(&ws_config);
            }
        }
    }
}

pub struct ConfigurationRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ConfigurationRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.configuration")),
            dependencies: &[],
        }
    }
}

impl ConfigurationRuntime {
    fn load_layered_config(paths: &AiyraPaths) -> Configuration {
        let mut config = Configuration::default();

        // 1. Global Config
        let global_config_path = paths.config_dir.join("config.toml");
        if let Ok(content) = std::fs::read_to_string(&global_config_path) {
            if let Ok(global_config) = toml::from_str::<Configuration>(&content) {
                config.merge(&global_config);
            }
        } else {
            // Write default to disk
            if let Ok(toml_str) = toml::to_string(&config) {
                std::fs::write(&global_config_path, toml_str).ok();
            }
        }

        // Env variables
        if let Ok(val) = std::env::var("AIYRA_BOOT_TIMEOUT_MS") {
            if let Ok(parsed) = val.parse::<u64>() {
                config.boot_timeout_ms = parsed;
            }
        }

        config
    }
}

#[async_trait]
impl UniversalRuntime for ConfigurationRuntime {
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
        let paths = AiyraPaths::default_paths()?;
        let config = Self::load_layered_config(&paths);

        let service = Arc::new(ConfigurationService {
            paths,
            config: RwLock::new(config),
        });

        container
            .register(ServiceScope::Singleton, "ConfigurationService", service)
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
        metrics.insert("loaded".to_string(), "true".to_string());
        metrics.insert("paths_initialized".to_string(), "true".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
