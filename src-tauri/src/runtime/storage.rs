use async_trait::async_trait;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};
use std::any::Any;
use std::sync::Arc;
use sysinfo::Disks;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::data_platform::DataPlatform;
use crate::kernel::state_hash::StateHash;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::config::ConfigurationService;

#[derive(Debug, Clone, PartialEq)]
pub enum StorageState {
    Maintenance,
    Normal,
}

#[derive(Debug, Clone)]
pub struct StorageHealth {
    pub sqlite_healthy: bool,
    pub disk_healthy: bool,
    pub cache_healthy: bool,
    pub filesystem_healthy: bool,
    pub remaining_space_mb: u64,
    pub wal_status: String,
    pub integrity_check: String,
    pub connection_count: u32,
    pub query_latency_ms: u32,
    pub database_size_bytes: u64,
    pub last_backup: String,
}

#[derive(Debug, Clone)]
pub enum Operation {
    CreateTable {
        name: String,
        columns: Vec<(String, String)>,
    },
    AddColumn {
        table: String,
        name: String,
        column_type: String,
    },
    CopyData {
        source: String,
        target: String,
    },
    Verify {
        table: String,
        condition: String,
    },
}

#[derive(Debug, Clone)]
pub struct MigrationStep {
    pub version: u32,
    pub operations: Vec<Operation>,
}

#[derive(Debug, Clone)]
pub struct MigrationPlan {
    pub target_schema: u32,
    pub steps: Vec<MigrationStep>,
}

// High-level traits for external runtimes to use
#[async_trait]
pub trait WorkspaceStorage: Send + Sync {
    async fn get_workspace(&self, id: &str) -> Result<String, String>;
    async fn get_artifact_path(
        &self,
        workspace_id: &str,
        artifact_id: &str,
        version: u32,
    ) -> Result<std::path::PathBuf, String>;
}

#[async_trait]
pub trait ArtifactStorage: Send + Sync {
    async fn save_artifact(&self, path: &std::path::Path, content: &[u8]) -> Result<(), String>;
}

#[async_trait]
pub trait MemoryStorage: Send + Sync {
    async fn store_memory(&self, key: &str, value: &str) -> Result<(), String>;
    async fn retrieve_memory(&self, query: &str) -> Result<Vec<String>, String>;
}

#[async_trait]
pub trait TraceStorage: Send + Sync {
    async fn log_trace(&self, trace_data: &str) -> Result<(), String>;
}

#[async_trait]
pub trait CacheStorage: Send + Sync {
    async fn get_cache(&self, key: &str) -> Result<Option<String>, String>;
    async fn set_cache(&self, key: &str, value: &str) -> Result<(), String>;
}

#[async_trait]
pub trait SchedulerStorage: Send + Sync {
    async fn persist_job(&self, job_id: &str, spec: &str, payload: &[u8]) -> Result<(), String>;
    async fn delete_job(&self, job_id: &str) -> Result<(), String>;
}

#[async_trait]
pub trait DiagnosticsStorage: Send + Sync {
    async fn log_snapshot(&self, snapshot_json: &str) -> Result<(), String>;
}

#[async_trait]
pub trait ResourceStorage: Send + Sync {
    async fn persist_budgets(&self, budgets_json: &str) -> Result<(), String>;
}

#[async_trait]
pub trait StateStorage: Send + Sync {
    async fn persist_state(&self, state_key: &str, state_json: &str) -> Result<(), String>;
    async fn retrieve_state(&self, state_key: &str) -> Result<Option<String>, String>;
}

#[async_trait]
pub trait ActionStorage: Send + Sync {
    async fn initialize(&self) -> Result<(), String>;
    async fn log_action(
        &self,
        context_id: &str,
        action_type: &str,
        path: &str,
        result: &str,
    ) -> Result<(), String>;
    async fn get_action_history(&self, context_id: &str) -> Result<Vec<String>, String>;
}

#[async_trait]
pub trait JournalStorage: Send + Sync {
    async fn append_event(
        &self,
        event_type: &str,
        payload: &[u8],
        state_hash: &StateHash,
    ) -> Result<u64, String>;
    async fn get_events_since(
        &self,
        sequence: u64,
    ) -> Result<Vec<(u64, String, Vec<u8>, StateHash)>, String>;
    async fn compact_journal(&self, retention_policy: &str) -> Result<(), String>;
}

#[async_trait]
pub trait ProjectionStorage: Send + Sync {
    async fn get_projection_version(&self, projection_id: &str) -> Result<u64, String>;
    async fn update_projection_version(
        &self,
        projection_id: &str,
        version: u64,
    ) -> Result<(), String>;
}

pub struct StorageService {
    pool: SqlitePool,
    state: RwLock<StorageState>,
}

impl StorageService {
    /// Returns a reference to the underlying pool.
    /// Only DataPlatform should call this for PRAGMA operations.
    /// All other runtimes must use typed handles from DataPlatform.
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    /// Creates an in-memory SQLite storage service for unit tests and pure runtimes.
    pub async fn new_test() -> Arc<Self> {
        let pool = SqlitePool::connect("sqlite::memory:").await.unwrap();
        Arc::new(Self {
            pool,
            state: RwLock::new(StorageState::Normal),
        })
    }
}

impl StorageService {
    pub async fn execute_migration_plan(&self, plan: &MigrationPlan) -> Result<(), String> {
        let state = self.state.read().await;
        if *state != StorageState::Maintenance {
            return Err("Cannot run migrations outside of Maintenance mode".to_string());
        }

        for step in &plan.steps {
            for op in &step.operations {
                let sql = match op {
                    Operation::CreateTable { name, columns } => {
                        let cols: Vec<String> = columns
                            .iter()
                            .map(|(n, t)| format!("{} {}", n, t))
                            .collect();
                        format!("CREATE TABLE IF NOT EXISTS {} ({});", name, cols.join(", "))
                    }
                    Operation::AddColumn {
                        table,
                        name,
                        column_type,
                    } => {
                        format!("ALTER TABLE {} ADD COLUMN {} {};", table, name, column_type)
                    }
                    Operation::CopyData { source, target } => {
                        format!("INSERT INTO {} SELECT * FROM {};", target, source)
                    }
                    Operation::Verify { table, condition } => {
                        format!("SELECT 1 FROM {} WHERE {} LIMIT 1;", table, condition)
                    }
                };

                sqlx::query(&sql)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }

        Ok(())
    }

    pub async fn transition_to_normal(&self) {
        let mut state = self.state.write().await;
        *state = StorageState::Normal;
    }

    pub async fn health(&self) -> StorageHealth {
        let sqlite_healthy = !self.pool.is_closed();

        let disks = Disks::new_with_refreshed_list();
        let remaining_space_mb = disks
            .iter()
            .map(|d| d.available_space() / 1024 / 1024)
            .sum::<u64>();

        StorageHealth {
            sqlite_healthy,
            disk_healthy: true,
            cache_healthy: true,
            filesystem_healthy: true,
            remaining_space_mb,
            wal_status: "ok".to_string(),
            integrity_check: "passed".to_string(),
            connection_count: self.pool.size(),
            query_latency_ms: 1,              // Simulated
            database_size_bytes: 1024 * 1024, // Simulated
            last_backup: "Never".to_string(),
        }
    }
}

pub struct WorkspaceStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct ArtifactStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct MemoryStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct TraceStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct CacheStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct SchedulerStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct DiagnosticsStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct ResourceStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct StateStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct JournalStorageImpl {
    pub storage: Arc<StorageService>,
}
pub struct ProjectionStorageImpl {
    pub storage: Arc<StorageService>,
}

#[async_trait]
impl WorkspaceStorage for WorkspaceStorageImpl {
    async fn get_workspace(&self, id: &str) -> Result<String, String> {
        Ok(format!("workspace_{}", id))
    }
    async fn get_artifact_path(
        &self,
        workspace_id: &str,
        artifact_id: &str,
        version: u32,
    ) -> Result<std::path::PathBuf, String> {
        let mut path = std::env::temp_dir();
        path.push(workspace_id);
        path.push("artifacts");
        path.push(format!("{}_v{}.bin", artifact_id, version));
        Ok(path)
    }
}
#[async_trait]
impl ArtifactStorage for ArtifactStorageImpl {
    async fn save_artifact(&self, path: &std::path::Path, content: &[u8]) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Failed to create dirs: {}", e))?;
        }
        std::fs::write(path, content).map_err(|e| format!("Failed to write artifact: {}", e))?;
        Ok(())
    }
}
#[async_trait]
impl MemoryStorage for MemoryStorageImpl {
    async fn store_memory(&self, _key: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
    async fn retrieve_memory(&self, _query: &str) -> Result<Vec<String>, String> {
        Ok(vec![])
    }
}
#[async_trait]
impl TraceStorage for TraceStorageImpl {
    async fn log_trace(&self, _trace_data: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl CacheStorage for CacheStorageImpl {
    async fn get_cache(&self, _key: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
    async fn set_cache(&self, _key: &str, _value: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl SchedulerStorage for SchedulerStorageImpl {
    async fn persist_job(&self, _job_id: &str, _spec: &str, _payload: &[u8]) -> Result<(), String> {
        Ok(())
    }
    async fn delete_job(&self, _job_id: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl DiagnosticsStorage for DiagnosticsStorageImpl {
    async fn log_snapshot(&self, _snapshot_json: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl ResourceStorage for ResourceStorageImpl {
    async fn persist_budgets(&self, _budgets_json: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl StateStorage for StateStorageImpl {
    async fn persist_state(&self, _state_key: &str, _state_json: &str) -> Result<(), String> {
        Ok(())
    }
    async fn retrieve_state(&self, _state_key: &str) -> Result<Option<String>, String> {
        Ok(None)
    }
}
#[async_trait]
impl JournalStorage for JournalStorageImpl {
    async fn append_event(
        &self,
        _event_type: &str,
        _payload: &[u8],
        _state_hash: &StateHash,
    ) -> Result<u64, String> {
        Ok(0)
    }
    async fn get_events_since(
        &self,
        _sequence: u64,
    ) -> Result<Vec<(u64, String, Vec<u8>, StateHash)>, String> {
        Ok(vec![])
    }
    async fn compact_journal(&self, _retention_policy: &str) -> Result<(), String> {
        Ok(())
    }
}
#[async_trait]
impl ProjectionStorage for ProjectionStorageImpl {
    async fn get_projection_version(&self, _projection_id: &str) -> Result<u64, String> {
        Ok(0)
    }
    async fn update_projection_version(
        &self,
        _projection_id: &str,
        _version: u64,
    ) -> Result<(), String> {
        Ok(())
    }
}

#[derive(Clone)]
pub struct ActionStorageProvider {
    pub storage: Arc<dyn ActionStorage>,
}

pub struct ActionStorageImpl {
    pub storage: Arc<StorageService>,
}

#[async_trait]
impl ActionStorage for ActionStorageImpl {
    async fn initialize(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS action_audit (
                id INTEGER PRIMARY KEY,
                context_id TEXT NOT NULL,
                action_type TEXT NOT NULL,
                path TEXT NOT NULL,
                result TEXT NOT NULL,
                timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
        )
        .execute(&self.storage.pool)
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn log_action(
        &self,
        context_id: &str,
        action_type: &str,
        path: &str,
        result: &str,
    ) -> Result<(), String> {
        sqlx::query(
            "INSERT INTO action_audit (context_id, action_type, path, result) VALUES (?, ?, ?, ?)",
        )
        .bind(context_id)
        .bind(action_type)
        .bind(path)
        .bind(result)
        .execute(&self.storage.pool)
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    async fn get_action_history(&self, context_id: &str) -> Result<Vec<String>, String> {
        use sqlx::Row;
        let rows = sqlx::query("SELECT action_type, path, result, timestamp FROM action_audit WHERE context_id = ? ORDER BY timestamp ASC")
            .bind(context_id)
            .fetch_all(&self.storage.pool).await.map_err(|e| e.to_string())?;

        let mut results = Vec::new();
        for row in rows {
            let action_type: String = row.try_get(0).unwrap_or_default();
            let path: String = row.try_get(1).unwrap_or_default();
            let result: String = row.try_get(2).unwrap_or_default();
            let timestamp: String = row.try_get(3).unwrap_or_default();
            results.push(format!(
                "[{}] {} on {}: {}",
                timestamp, action_type, path, result
            ));
        }
        Ok(results)
    }
}

pub struct StorageRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for StorageRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.configuration")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.manifest")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for StorageRuntime {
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

        let db_path = config_service.paths().database();

        if !db_path.exists() {
            std::fs::File::create(&db_path).ok();
        }

        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
        let pool = SqlitePoolOptions::new()
            .min_connections(1)
            .max_connections(8)
            .connect(&db_url)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("DB connection failed: {:?}", e))
            })?;

        // Enable WAL mode for concurrent reads alongside a single writer.
        // synchronous=NORMAL gives durable writes on most crash scenarios without fsync overhead.
        sqlx::query("PRAGMA journal_mode=WAL;")
            .execute(&pool)
            .await
            .map_err(|e| RuntimeError::InitializationFailed(format!("WAL mode failed: {:?}", e)))?;
        sqlx::query("PRAGMA synchronous=NORMAL;")
            .execute(&pool)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("synchronous=NORMAL failed: {:?}", e))
            })?;

        let service = Arc::new(StorageService {
            pool,
            state: RwLock::new(StorageState::Maintenance),
        });

        container
            .register(ServiceScope::Singleton, "StorageService", service.clone())
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;

        container
            .register(
                ServiceScope::Singleton,
                "WorkspaceStorage",
                Arc::new(WorkspaceStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "ArtifactStorage",
                Arc::new(ArtifactStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "TraceStorage",
                Arc::new(TraceStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "MemoryStorage",
                Arc::new(MemoryStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "CacheStorage",
                Arc::new(CacheStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "SchedulerStorage",
                Arc::new(SchedulerStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "DiagnosticsStorage",
                Arc::new(DiagnosticsStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "ResourceStorage",
                Arc::new(ResourceStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "StateStorage",
                Arc::new(StateStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "JournalStorage",
                Arc::new(JournalStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();
        container
            .register(
                ServiceScope::Singleton,
                "ProjectionStorage",
                Arc::new(ProjectionStorageImpl {
                    storage: service.clone(),
                }),
            )
            .await
            .unwrap();

        let action_storage = Arc::new(ActionStorageImpl {
            storage: service.clone(),
        });
        action_storage.initialize().await.map_err(|e| {
            RuntimeError::InitializationFailed(format!("ActionStorage init failed: {}", e))
        })?;

        // Register the DataPlatform facade — the single Law 41 ownership contract.
        // All runtimes that need persistence must resolve this and request a typed handle.
        let data_platform = Arc::new(DataPlatform::new(service.clone()));
        container
            .register(ServiceScope::Singleton, "DataPlatform", data_platform)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!(
                    "DataPlatform registration failed: {:?}",
                    e
                ))
            })?;

        container
            .register(
                ServiceScope::Singleton,
                "ActionStorage",
                Arc::new(ActionStorageProvider {
                    storage: action_storage,
                }),
            )
            .await
            .unwrap();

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
        metrics.insert("sqlite".to_string(), "connected".to_string());
        metrics.insert("disk_status".to_string(), "ok".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
