use async_trait::async_trait;
use std::any::Any;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::manifest::ManifestService;
use crate::runtime::storage::{MigrationPlan, MigrationStep, Operation};

pub struct MigrationRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for MigrationRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.migration")),
            dependencies: &[RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage"))],
        }
    }
}

impl MigrationRuntime {
    fn generate_migration_plan(
        &self,
        current_schema: u32,
        target_schema: u32,
    ) -> Option<MigrationPlan> {
        if current_schema >= target_schema {
            return None;
        }

        let mut steps = Vec::new();
        if current_schema < 2 {
            steps.push(MigrationStep {
                version: 2,
                operations: vec![
                    Operation::CreateTable {
                        name: "workspaces".to_string(),
                        columns: vec![
                            ("id".to_string(), "TEXT PRIMARY KEY".to_string()),
                            ("data".to_string(), "TEXT".to_string()),
                        ],
                    },
                    Operation::CreateTable {
                        name: "artifacts".to_string(),
                        columns: vec![
                            ("id".to_string(), "TEXT PRIMARY KEY".to_string()),
                            ("content".to_string(), "TEXT".to_string()),
                        ],
                    },
                    Operation::CreateTable {
                        name: "memory".to_string(),
                        columns: vec![
                            ("key".to_string(), "TEXT PRIMARY KEY".to_string()),
                            ("value".to_string(), "TEXT".to_string()),
                        ],
                    },
                    Operation::CreateTable {
                        name: "traces".to_string(),
                        columns: vec![
                            (
                                "id".to_string(),
                                "INTEGER PRIMARY KEY AUTOINCREMENT".to_string(),
                            ),
                            ("data".to_string(), "TEXT".to_string()),
                        ],
                    },
                    Operation::CreateTable {
                        name: "cache".to_string(),
                        columns: vec![
                            ("key".to_string(), "TEXT PRIMARY KEY".to_string()),
                            ("value".to_string(), "TEXT".to_string()),
                        ],
                    },
                ],
            });
        }

        Some(MigrationPlan {
            target_schema,
            steps,
        })
    }
}

#[async_trait]
impl UniversalRuntime for MigrationRuntime {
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
        let manifest_service = container
            .resolve::<ManifestService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;
        let storage = container
            .resolve::<crate::runtime::storage::StorageService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;
        let mut manifest = manifest_service.get().await;

        let target_schema = 2;

        if manifest.schema_version < target_schema || manifest.migration_required {
            if let Some(plan) = self.generate_migration_plan(manifest.schema_version, target_schema)
            {
                storage
                    .execute_migration_plan(&plan)
                    .await
                    .map_err(|e| RuntimeError::InitializationFailed(e.to_string()))?;
            }

            manifest.schema_version = target_schema;
            manifest.migration_required = false;
            manifest_service
                .update(manifest)
                .await
                .map_err(|e| RuntimeError::InitializationFailed(e.to_string()))?;
        }

        storage.transition_to_normal().await;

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
        metrics.insert("status".to_string(), "ready".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
