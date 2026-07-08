/// # DataPlatform — Unified Data Ownership Contract
///
/// **Law 41 Implementation:** Every persistent object type in AIYRA has exactly one owner.
/// The DataPlatform is that owner. All runtimes that need to persist state receive a
/// typed storage handle from this facade — they never hold a raw SqlitePool.
///
/// ## Design Decisions
///
/// 1. **Facade over StorageService:** DataPlatform is not a replacement for StorageService.
///    It is the official public contract surface. StorageService remains the implementation
///    detail behind it.
///
/// 2. **WAL Mode:** All SQLite connections open with journal_mode=WAL and synchronous=NORMAL.
///    This enables concurrent readers alongside a single writer without lock contention.
///
/// 3. **Integrity Check:** `integrity_check()` runs PRAGMA integrity_check at boot.
///    Boot fails fast if the database is corrupt — no silent data loss.
///
/// 4. **Connection Limits:** Pool is bounded at min=1, max=8 connections.
///    This prevents connection explosion under concurrent runtime initialization.
///
/// 5. **Stability Tier:** Experimental (Law 42 — API Stability).
///    Callers should expect API changes as the full data ownership model matures.
use std::sync::Arc;

use crate::runtime::storage::StorageService;

/// Typed storage handle for artifact persistence.
/// Only ArtifactRuntime may write through this handle.
#[allow(dead_code)]
pub struct ArtifactDataHandle {
    pub(crate) service: Arc<StorageService>,
}

/// Typed storage handle for memory/embedding persistence.
/// Only MemoryRuntime may write through this handle.
#[allow(dead_code)]
pub struct MemoryDataHandle {
    pub(crate) service: Arc<StorageService>,
}

impl MemoryDataHandle {
    /// Initialize the memory persistence table.
    pub async fn initialize(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS memory_entries (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL,
                timestamp DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
        )
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Stores a serialized memory entry key-value pair.
    pub async fn store_memory(&self, key: &str, value: &str) -> Result<(), String> {
        sqlx::query("INSERT OR REPLACE INTO memory_entries (key, value) VALUES (?, ?)")
            .bind(key)
            .bind(value)
            .execute(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Retrieves serialized memory entries matching the search query.
    pub async fn retrieve_memory(&self, query: &str) -> Result<Vec<String>, String> {
        use sqlx::Row;
        let query_pattern = format!("%{}%", query);
        let rows = sqlx::query(
            "SELECT value FROM memory_entries WHERE key LIKE ? OR value LIKE ? ORDER BY timestamp DESC",
        )
        .bind(&query_pattern)
        .bind(&query_pattern)
        .fetch_all(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;

        let mut results = Vec::new();
        for row in rows {
            let val: String = row.try_get(0).unwrap_or_default();
            results.push(val);
        }
        Ok(results)
    }
}

/// Typed storage handle for scheduler job persistence.
/// Only SchedulerRuntime may write through this handle.
#[allow(dead_code)]
pub struct SchedulerDataHandle {
    pub(crate) service: Arc<StorageService>,
}

/// Typed storage handle for state key-value persistence.
/// Only ExecutionRuntime may write through this handle.
#[allow(dead_code)]
#[derive(Clone)]
pub struct StateDataHandle {
    pub(crate) service: Arc<StorageService>,
}

impl StateDataHandle {
    /// Initialize the universal objects table.
    pub async fn initialize(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS universal_objects (
                id TEXT PRIMARY KEY,
                owner_runtime TEXT NOT NULL,
                payload_type TEXT NOT NULL,
                data TEXT NOT NULL,
                updated_at INTEGER NOT NULL
            )",
        )
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Stores a serialized UniversalObject in the database.
    pub async fn store_object(
        &self,
        id: &str,
        owner: &str,
        payload_type: &str,
        data: &str,
        updated_at: u64,
    ) -> Result<(), String> {
        sqlx::query(
            "INSERT OR REPLACE INTO universal_objects (id, owner_runtime, payload_type, data, updated_at) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(id)
        .bind(owner)
        .bind(payload_type)
        .bind(data)
        .bind(updated_at as i64)
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Retrieves a serialized UniversalObject's data and update timestamp by ID.
    pub async fn retrieve_object(&self, id: &str) -> Result<Option<(String, u64)>, String> {
        use sqlx::Row;
        let row = sqlx::query("SELECT data, updated_at FROM universal_objects WHERE id = ?")
            .bind(id)
            .fetch_optional(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;

        if let Some(r) = row {
            let data: String = r.try_get(0).unwrap_or_default();
            let updated_at: i64 = r.try_get(1).unwrap_or_default();
            Ok(Some((data, updated_at as u64)))
        } else {
            Ok(None)
        }
    }

    /// Deletes a UniversalObject from the database by ID.
    pub async fn delete_object(&self, id: &str) -> Result<(), String> {
        sqlx::query("DELETE FROM universal_objects WHERE id = ?")
            .bind(id)
            .execute(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Retrieves all serialized UniversalObjects from the database.
    pub async fn retrieve_all_objects(&self) -> Result<Vec<(String, u64)>, String> {
        use sqlx::Row;
        let rows = sqlx::query("SELECT data, updated_at FROM universal_objects")
            .fetch_all(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;

        let mut results = Vec::new();
        for r in rows {
            let data: String = r.try_get(0).unwrap_or_default();
            let updated_at: i64 = r.try_get(1).unwrap_or_default();
            results.push((data, updated_at as u64));
        }
        Ok(results)
    }
}

/// Typed storage handle for journal/event-sourcing persistence.
/// Only JournalRuntime may write through this handle.
#[derive(Clone)]
pub struct JournalDataHandle {
    pub(crate) service: Arc<StorageService>,
}

impl JournalDataHandle {
    /// Initialize the journal events table.
    pub async fn initialize(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS journal_events (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                stream_id TEXT NOT NULL,
                event_type TEXT NOT NULL,
                payload TEXT NOT NULL,
                timestamp INTEGER NOT NULL
            )",
        )
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Append a new event to a stream (e.g. a saga_id).
    pub async fn append_event(
        &self,
        stream_id: &str,
        event_type: &str,
        payload: &str,
    ) -> Result<u64, String> {
        use sqlx::Row;
        let ts = chrono::Utc::now().timestamp_millis();

        let result = sqlx::query(
            "INSERT INTO journal_events (stream_id, event_type, payload, timestamp) VALUES (?, ?, ?, ?) RETURNING id",
        )
        .bind(stream_id)
        .bind(event_type)
        .bind(payload)
        .bind(ts)
        .fetch_one(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;

        let id: i64 = result.try_get(0).map_err(|e| e.to_string())?;
        Ok(id as u64)
    }

    /// Retrieve all events for a stream, ordered by timestamp/id ascending.
    pub async fn get_stream(&self, stream_id: &str) -> Result<Vec<(String, String, u64)>, String> {
        use sqlx::Row;
        let rows = sqlx::query(
            "SELECT event_type, payload, timestamp FROM journal_events WHERE stream_id = ? ORDER BY id ASC",
        )
        .bind(stream_id)
        .fetch_all(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;

        let mut events = Vec::new();
        for r in rows {
            let event_type: String = r.try_get(0).unwrap_or_default();
            let payload: String = r.try_get(1).unwrap_or_default();
            let ts: i64 = r.try_get(2).unwrap_or_default();
            events.push((event_type, payload, ts as u64));
        }
        Ok(events)
    }
}

/// Typed storage handle for workspace metadata persistence.
/// Only WorkspaceRuntime may write through this handle.
#[allow(dead_code)]
pub struct WorkspaceDataHandle {
    pub(crate) service: Arc<StorageService>,
}

/// Typed storage handle for diagnostics/trace persistence.
#[allow(dead_code)]
pub struct DiagnosticsDataHandle {
    pub(crate) service: Arc<StorageService>,
}

/// Typed storage handle for security secrets persistence.
/// Only SecurityRuntime/SecretVault may write through this handle.
#[derive(Clone)]
pub struct SecretDataHandle {
    pub(crate) service: Arc<StorageService>,
}

impl SecretDataHandle {
    /// Initialize the security secrets table.
    pub async fn initialize(&self) -> Result<(), String> {
        sqlx::query(
            "CREATE TABLE IF NOT EXISTS security_secrets (
                key TEXT PRIMARY KEY,
                ciphertext BLOB NOT NULL,
                nonce BLOB NOT NULL,
                created_at INTEGER NOT NULL
            )",
        )
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Stores an encrypted secret key-value pair.
    pub async fn store_secret(
        &self,
        key: &str,
        ciphertext: &[u8],
        nonce: &[u8],
    ) -> Result<(), String> {
        sqlx::query(
            "INSERT OR REPLACE INTO security_secrets (key, ciphertext, nonce, created_at) VALUES (?, ?, ?, ?)",
        )
        .bind(key)
        .bind(ciphertext)
        .bind(nonce)
        .bind(chrono::Utc::now().timestamp())
        .execute(self.service.pool())
        .await
        .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Retrieves an encrypted secret by key.
    pub async fn retrieve_secret(&self, key: &str) -> Result<Option<(Vec<u8>, Vec<u8>)>, String> {
        use sqlx::Row;
        let row = sqlx::query("SELECT ciphertext, nonce FROM security_secrets WHERE key = ?")
            .bind(key)
            .fetch_optional(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;

        if let Some(r) = row {
            let ciphertext: Vec<u8> = r.try_get(0).map_err(|e| e.to_string())?;
            let nonce: Vec<u8> = r.try_get(1).map_err(|e| e.to_string())?;
            Ok(Some((ciphertext, nonce)))
        } else {
            Ok(None)
        }
    }

    /// Deletes a secret by key.
    pub async fn delete_secret(&self, key: &str) -> Result<(), String> {
        sqlx::query("DELETE FROM security_secrets WHERE key = ?")
            .bind(key)
            .execute(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Lists all secret keys.
    pub async fn list_keys(&self) -> Result<Vec<String>, String> {
        use sqlx::Row;
        let rows = sqlx::query("SELECT key FROM security_secrets ORDER BY key ASC")
            .fetch_all(self.service.pool())
            .await
            .map_err(|e| e.to_string())?;

        let mut keys = Vec::new();
        for r in rows {
            let k: String = r.try_get(0).map_err(|e| e.to_string())?;
            keys.push(k);
        }
        Ok(keys)
    }
}

/// Result of the DataPlatform integrity check at boot.
#[derive(Debug)]
pub struct IntegrityReport {
    pub passed: bool,
    pub wal_mode_active: bool,
    pub details: String,
}

/// The unified data ownership facade.
///
/// Created once by StorageRuntime during initialization.
/// All runtimes that require persistence receive their typed handle from here.
#[derive(Clone)]
pub struct DataPlatform {
    service: Arc<StorageService>,
}

impl DataPlatform {
    /// Create a DataPlatform wrapping an initialized StorageService.
    pub fn new(service: Arc<StorageService>) -> Self {
        Self { service }
    }

    /// Run a boot-time integrity check.
    /// Returns `IntegrityReport` describing the database state.
    /// The boot pipeline should treat `passed=false` as a fatal error.
    pub async fn integrity_check(&self) -> IntegrityReport {
        use sqlx::Row;

        // Check WAL mode
        let wal_result = sqlx::query("PRAGMA journal_mode;")
            .fetch_one(self.service.pool())
            .await;

        let wal_mode_active = match &wal_result {
            Ok(row) => {
                let mode: String = row.try_get(0).unwrap_or_default();
                mode.to_lowercase() == "wal"
            }
            Err(_) => false,
        };

        // Run integrity check
        let integrity_result = sqlx::query("PRAGMA integrity_check;")
            .fetch_one(self.service.pool())
            .await;

        let (passed, details) = match integrity_result {
            Ok(row) => {
                let result: String = row.try_get(0).unwrap_or_else(|_| "unknown".to_string());
                let ok = result.to_lowercase() == "ok";
                (ok, result)
            }
            Err(e) => (false, format!("integrity_check failed: {}", e)),
        };

        IntegrityReport {
            passed,
            wal_mode_active,
            details,
        }
    }

    /// Returns the storage service's health status.
    pub async fn health(&self) -> crate::runtime::storage::StorageHealth {
        self.service.health().await
    }

    // -------------------------------------------------------------------------
    // Typed handle constructors — only callable from authorized runtimes.
    // Each runtime receives exactly the handle type it is permitted to use.
    // -------------------------------------------------------------------------

    pub fn artifact_handle(&self) -> ArtifactDataHandle {
        ArtifactDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn memory_handle(&self) -> MemoryDataHandle {
        MemoryDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn scheduler_handle(&self) -> SchedulerDataHandle {
        SchedulerDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn state_handle(&self) -> StateDataHandle {
        StateDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn journal_handle(&self) -> JournalDataHandle {
        JournalDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn workspace_handle(&self) -> WorkspaceDataHandle {
        WorkspaceDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn diagnostics_handle(&self) -> DiagnosticsDataHandle {
        DiagnosticsDataHandle {
            service: self.service.clone(),
        }
    }

    pub fn secret_handle(&self) -> SecretDataHandle {
        SecretDataHandle {
            service: self.service.clone(),
        }
    }
}
