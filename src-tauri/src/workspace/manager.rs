use super::models::*;
use crate::runtime::clock::ClockRuntime;
use crate::runtime::error::AiyraError;
use crate::runtime::event_stream::{AiyraEvent, EventStream};
use sqlx::SqlitePool;
use std::fs;
use std::path::PathBuf;
use sysinfo::System;

#[derive(Clone)]
pub struct WorkspaceManager {
    pool: SqlitePool,
    event_stream: EventStream,
    base_path: PathBuf,
}

impl WorkspaceManager {
    pub fn new(pool: SqlitePool, event_stream: EventStream, base_path: PathBuf) -> Self {
        Self {
            pool,
            event_stream,
            base_path,
        }
    }

    pub async fn create(&self, name: &str) -> Result<WorkspaceMetadata, AiyraError> {
        let id = crate::runtime::types::WorkspaceId::new().to_string();
        let active_dir = self.base_path.join("Active").join(&id);

        // 1. Scaffolding Layout
        let aiyra_dir = active_dir.join(".aiyra");
        fs::create_dir_all(&aiyra_dir)?;
        fs::create_dir_all(aiyra_dir.join("memory"))?;
        fs::create_dir_all(aiyra_dir.join("traces"))?;
        fs::create_dir_all(aiyra_dir.join("snapshots"))?;
        fs::create_dir_all(aiyra_dir.join("state"))?;
        fs::create_dir_all(aiyra_dir.join("cache"))?;
        fs::create_dir_all(active_dir.join("artifacts"))?;
        fs::create_dir_all(active_dir.join("scratch"))?;

        // 2. Metadata & Manifest
        let metadata = WorkspaceMetadata {
            core: WorkspaceCore {
                id: id.clone(),
                version: 1,
                created_at: ClockRuntime::now(),
                status: WorkspaceStatus::Active,
                schema_version: "1.0.0".to_string(),
            },
            stats: WorkspaceStats {
                total_tasks: 0,
                total_cost: 0.0,
            },
        };

        let manifest = WorkspaceManifest {
            runtime_version: "1.0.0".to_string(),
            required_tools: vec!["filesystem".to_string(), "terminal".to_string()],
            required_models: vec!["claude-3-5-sonnet".to_string()],
            minimum_aiyra: "1.0.0".to_string(),
        };

        let metadata_toml =
            toml::to_string(&metadata).map_err(|e| AiyraError::Config(e.to_string()))?;
        let manifest_toml =
            toml::to_string(&manifest).map_err(|e| AiyraError::Config(e.to_string()))?;

        fs::write(aiyra_dir.join("metadata.toml"), metadata_toml)?;
        fs::write(aiyra_dir.join("manifest.toml"), manifest_toml)?;

        // 3. SQLite Global Index
        sqlx::query(
            r#"
            INSERT INTO workspaces (id, name, path, status, created_at, last_accessed)
            VALUES (?1, ?2, ?3, ?4, ?5, ?5)
            "#,
        )
        .bind(&id)
        .bind(name)
        .bind(active_dir.to_string_lossy().to_string())
        .bind("active")
        .bind(metadata.core.created_at)
        .execute(&self.pool)
        .await?;

        // 4. Emit Event
        self.event_stream.emit(AiyraEvent::WorkspaceCreated {
            id: id.clone(),
            name: name.to_string(),
        });

        Ok(metadata)
    }

    pub async fn open(&self, id: &str, session_id: &str) -> Result<WorkspaceMetadata, AiyraError> {
        // Fetch path from SQLite
        let row: (String, String) =
            sqlx::query_as("SELECT path, status FROM workspaces WHERE id = ?1")
                .bind(id)
                .fetch_one(&self.pool)
                .await?;

        let path = PathBuf::from(row.0);
        let status = row.1;

        if status != "active" {
            return Err(AiyraError::Workspace(format!(
                "Workspace {} is not active (status: {})",
                id, status
            )));
        }

        let aiyra_dir = path.join(".aiyra");

        // Validation
        if !aiyra_dir.exists() {
            return Err(AiyraError::Workspace(
                "Corrupted: .aiyra directory missing".to_string(),
            ));
        }

        let metadata_str = fs::read_to_string(aiyra_dir.join("metadata.toml"))?;
        let metadata: WorkspaceMetadata =
            toml::from_str(&metadata_str).map_err(|e| AiyraError::Config(e.to_string()))?;

        // Locking strategy
        let lock_path = aiyra_dir.join(".lock");
        if lock_path.exists() {
            let lock_str = fs::read_to_string(&lock_path)?;
            if let Ok(existing_lock) = serde_json::from_str::<WorkspaceLock>(&lock_str) {
                // Check if PID is alive
                let mut sys = System::new_all();
                sys.refresh_all();
                let pid = sysinfo::Pid::from_u32(existing_lock.pid);
                let is_alive = sys.process(pid).is_some();

                let now = ClockRuntime::now();
                let stale = (now - existing_lock.last_heartbeat).num_seconds() > 30;

                if is_alive && !stale {
                    return Err(AiyraError::Workspace(format!(
                        "Workspace is currently locked by PID {}",
                        existing_lock.pid
                    )));
                }
                // Lock is stale or dead, we can reap it
                fs::remove_file(&lock_path)?;
            }
        }

        // Acquire Lock
        let lock = WorkspaceLock {
            pid: std::process::id(),
            session_id: session_id.to_string(),
            started_at: ClockRuntime::now(),
            last_heartbeat: ClockRuntime::now(),
            engine_version: "1.0.0".to_string(),
        };
        fs::write(
            &lock_path,
            serde_json::to_string(&lock).map_err(|e| AiyraError::System(e.to_string()))?,
        )?;

        // Update last accessed
        sqlx::query("UPDATE workspaces SET last_accessed = ?1 WHERE id = ?2")
            .bind(ClockRuntime::now())
            .bind(id)
            .execute(&self.pool)
            .await?;

        self.event_stream
            .emit(AiyraEvent::WorkspaceOpened { id: id.to_string() });

        Ok(metadata)
    }

    pub async fn close(&self, id: &str) -> Result<(), AiyraError> {
        // Fetch path from SQLite
        let row: (String,) = sqlx::query_as("SELECT path FROM workspaces WHERE id = ?1")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        let path = PathBuf::from(row.0);
        let lock_path = path.join(".aiyra").join(".lock");

        if lock_path.exists() {
            fs::remove_file(&lock_path)?;
        }

        self.event_stream
            .emit(AiyraEvent::WorkspaceClosed { id: id.to_string() });
        Ok(())
    }

    pub async fn archive(&self, id: &str) -> Result<(), AiyraError> {
        let row: (String,) = sqlx::query_as("SELECT path FROM workspaces WHERE id = ?1")
            .bind(id)
            .fetch_one(&self.pool)
            .await?;

        let src_path = PathBuf::from(row.0);
        let dest_path = self.base_path.join("Archived").join(id);

        // Move directory
        fs::rename(&src_path, &dest_path)?;

        // Update DB
        sqlx::query("UPDATE workspaces SET status = 'archived', path = ?1 WHERE id = ?2")
            .bind(dest_path.to_string_lossy().to_string())
            .bind(id)
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
