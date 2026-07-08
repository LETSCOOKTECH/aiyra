use crate::kernel::universal::RuntimeId;
use async_trait::async_trait;
use dashmap::DashMap;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::SystemTime;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, instrument, warn};

#[derive(Debug, Default)]
pub struct RegistryMetrics {
    pub active_runtimes: AtomicUsize,
    pub total_registrations: AtomicU64,
    pub total_deregistrations: AtomicU64,
    pub total_evictions: AtomicU64,
    pub total_heartbeats: AtomicU64,
    pub total_timeouts: AtomicU64,
}

use super::errors::RegistryError;
use super::events::{RegistryEvent, RegistryEventPublisher};
use super::journal::{RegistryJournal, RegistryJournalEntry};
use super::queries::RuntimeFilter;
use super::state::{RegistrySnapshot, RuntimeState, RuntimeStatus};
use super::types::{RegistryConfig, RuntimeInfo};

#[async_trait]
pub trait RuntimeRegistry: Send + Sync {
    async fn register(&self, info: RuntimeInfo) -> Result<(), RegistryError>;
    async fn deregister(&self, id: RuntimeId) -> Result<(), RegistryError>;
    async fn get(&self, id: RuntimeId) -> Result<Option<RuntimeInfo>, RegistryError>;
    async fn list(&self, filter: RuntimeFilter) -> Result<Vec<RuntimeInfo>, RegistryError>;
    async fn update_heartbeat(&self, id: RuntimeId) -> Result<(), RegistryError>;
    async fn snapshot(&self) -> Result<RegistrySnapshot, RegistryError>;
}

#[derive(Clone)]
pub struct ConcurrentRuntimeRegistry {
    config: RegistryConfig,
    runtimes: Arc<DashMap<RuntimeId, RuntimeState>>,
    cancel_token: CancellationToken,
    event_publisher: Option<Arc<dyn RegistryEventPublisher>>,
    journal: Option<Arc<dyn RegistryJournal>>,
    metrics: Arc<RegistryMetrics>,
}

impl ConcurrentRuntimeRegistry {
    pub fn new(
        config: RegistryConfig,
        event_publisher: Option<Arc<dyn RegistryEventPublisher>>,
        journal: Option<Arc<dyn RegistryJournal>>,
    ) -> Self {
        Self {
            config,
            runtimes: Arc::new(DashMap::new()),
            cancel_token: CancellationToken::new(),
            event_publisher,
            journal,
            metrics: Arc::new(RegistryMetrics::default()),
        }
    }

    pub fn start_background_tasks(&self) {
        let registry = self.clone();
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_millis(
                registry.config.cleanup_interval_ms,
            ));
            loop {
                tokio::select! {
                    _ = interval.tick() => {
                        let _ = registry.evict_stale().await;
                    }
                    _ = registry.cancel_token.cancelled() => {
                        break;
                    }
                }
            }
        });
    }

    pub fn shutdown(&self) {
        self.cancel_token.cancel();
    }

    pub fn metrics(&self) -> Arc<RegistryMetrics> {
        self.metrics.clone()
    }

    #[instrument(skip(self, snapshot, entries))]
    pub async fn recover(
        &self,
        snapshot: Option<RegistrySnapshot>,
        entries: Vec<RegistryJournalEntry>,
    ) -> Result<(), RegistryError> {
        info!("Starting registry recovery");
        if let Some(snap) = snapshot {
            debug!(
                "Restoring from snapshot with {} entries",
                snap.entries.len()
            );
            for (id, state) in snap.entries {
                self.runtimes.insert(id, state);
                self.metrics.active_runtimes.fetch_add(1, Ordering::Relaxed);
            }
        }

        debug!("Applying {} journal entries", entries.len());
        for entry in entries {
            match entry {
                RegistryJournalEntry::Registered(info) => {
                    if !self.runtimes.contains_key(&info.id) {
                        self.runtimes.insert(
                            info.id.clone(),
                            RuntimeState {
                                info,
                                status: RuntimeStatus::Active,
                                last_heartbeat: SystemTime::now(),
                            },
                        );
                        self.metrics.active_runtimes.fetch_add(1, Ordering::Relaxed);
                    }
                }
                RegistryJournalEntry::Deregistered(id) | RegistryJournalEntry::Evicted(id) => {
                    if self.runtimes.remove(&id).is_some() {
                        self.metrics.active_runtimes.fetch_sub(1, Ordering::Relaxed);
                    }
                }
            }
        }
        info!(
            "Recovery complete. Active runtimes: {}",
            self.runtimes.len()
        );
        Ok(())
    }
}

#[async_trait]
impl RuntimeRegistry for ConcurrentRuntimeRegistry {
    #[instrument(skip(self))]
    async fn register(&self, info: RuntimeInfo) -> Result<(), RegistryError> {
        if self.runtimes.len() >= self.config.max_active_runtimes
            && !self.runtimes.contains_key(&info.id)
        {
            warn!(
                "Failed to register runtime {}: capacity exceeded",
                info.id.0
            );
            return Err(RegistryError::CapacityExceeded);
        }

        let state = RuntimeState {
            info: info.clone(),
            status: RuntimeStatus::Active,
            last_heartbeat: SystemTime::now(),
        };

        if self.runtimes.insert(info.id.clone(), state).is_none() {
            self.metrics.active_runtimes.fetch_add(1, Ordering::Relaxed);
        }
        self.metrics
            .total_registrations
            .fetch_add(1, Ordering::Relaxed);

        info!("Registered runtime {}", info.id.0);

        if let Some(journal) = &self.journal {
            let _ = journal
                .append(RegistryJournalEntry::Registered(info.clone()))
                .await;
        }

        if let Some(publisher) = &self.event_publisher {
            let _ = publisher
                .publish(RegistryEvent::RuntimeRegistered(info))
                .await;
        }

        Ok(())
    }

    #[instrument(skip(self))]
    async fn deregister(&self, id: RuntimeId) -> Result<(), RegistryError> {
        if self.runtimes.remove(&id).is_some() {
            self.metrics.active_runtimes.fetch_sub(1, Ordering::Relaxed);
            self.metrics
                .total_deregistrations
                .fetch_add(1, Ordering::Relaxed);
            info!("Deregistered runtime {}", id.0);

            if let Some(journal) = &self.journal {
                let _ = journal
                    .append(RegistryJournalEntry::Deregistered(id.clone()))
                    .await;
            }
            if let Some(publisher) = &self.event_publisher {
                let _ = publisher
                    .publish(RegistryEvent::RuntimeDeregistered(id))
                    .await;
            }
            Ok(())
        } else {
            debug!("Attempted to deregister unknown runtime {}", id.0);
            Err(RegistryError::NotFound(id.0.into_owned()))
        }
    }

    #[instrument(skip(self))]
    async fn get(&self, id: RuntimeId) -> Result<Option<RuntimeInfo>, RegistryError> {
        Ok(self
            .runtimes
            .get(&id)
            .map(|entry| entry.value().info.clone()))
    }

    #[instrument(skip(self))]
    async fn list(&self, filter: RuntimeFilter) -> Result<Vec<RuntimeInfo>, RegistryError> {
        let mut result = Vec::new();
        for entry in self.runtimes.iter() {
            let state = entry.value();
            if let Some(status) = filter.status {
                if state.status == status {
                    result.push(state.info.clone());
                }
            } else {
                result.push(state.info.clone());
            }
        }
        Ok(result)
    }

    #[instrument(skip(self))]
    async fn update_heartbeat(&self, id: RuntimeId) -> Result<(), RegistryError> {
        if let Some(mut state) = self.runtimes.get_mut(&id) {
            state.last_heartbeat = SystemTime::now();
            self.metrics
                .total_heartbeats
                .fetch_add(1, Ordering::Relaxed);
            debug!("Updated heartbeat for runtime {}", id.0);
            Ok(())
        } else {
            warn!("Failed to update heartbeat: runtime {} not found", id.0);
            Err(RegistryError::NotFound(id.0.into_owned()))
        }
    }

    #[instrument(skip(self))]
    async fn snapshot(&self) -> Result<RegistrySnapshot, RegistryError> {
        info!("Taking registry snapshot");
        let mut entries = std::collections::HashMap::new();
        for entry in self.runtimes.iter() {
            entries.insert(entry.key().clone(), entry.value().clone());
        }
        Ok(RegistrySnapshot {
            entries,
            timestamp: SystemTime::now(),
        })
    }
}

#[async_trait]
pub trait HeartbeatMonitor: Send + Sync {
    async fn monitor(&self) -> Result<(), RegistryError>;
}

#[async_trait]
pub trait StaleEvictor: Send + Sync {
    async fn evict_stale(&self) -> Result<(), RegistryError>;
}

#[async_trait]
impl StaleEvictor for ConcurrentRuntimeRegistry {
    #[instrument(skip(self))]
    async fn evict_stale(&self) -> Result<(), RegistryError> {
        let now = SystemTime::now();
        let timeout = std::time::Duration::from_millis(self.config.heartbeat_timeout_ms);
        let mut to_evict = Vec::new();
        let mut status_changes = Vec::new();

        // Stale Detection
        for mut entry in self.runtimes.iter_mut() {
            if let Ok(elapsed) = now.duration_since(entry.value().last_heartbeat) {
                if elapsed > timeout {
                    let old_status = entry.value().status;
                    if old_status != RuntimeStatus::Stale {
                        entry.value_mut().status = RuntimeStatus::Stale;
                        status_changes.push((
                            entry.key().clone(),
                            old_status,
                            RuntimeStatus::Stale,
                        ));
                        self.metrics.total_timeouts.fetch_add(1, Ordering::Relaxed);
                        warn!("Runtime {} marked as Stale (timeout)", entry.key().0);
                    }
                    to_evict.push(entry.key().clone());
                }
            }
        }

        if let Some(publisher) = &self.event_publisher {
            for (id, old_status, new_status) in status_changes {
                let _ = publisher
                    .publish(RegistryEvent::RuntimeStatusChanged {
                        id,
                        old_status,
                        new_status,
                    })
                    .await;
            }
        }

        // Eviction Engine: transition to Evicted and remove from active map
        for id in to_evict {
            if let Some((_, mut state)) = self.runtimes.remove(&id) {
                state.status = RuntimeStatus::Evicted;
                self.metrics.active_runtimes.fetch_sub(1, Ordering::Relaxed);
                self.metrics.total_evictions.fetch_add(1, Ordering::Relaxed);
                info!("Evicted runtime {}", id.0);

                if let Some(journal) = &self.journal {
                    let _ = journal
                        .append(RegistryJournalEntry::Evicted(id.clone()))
                        .await;
                }
                if let Some(publisher) = &self.event_publisher {
                    let _ = publisher
                        .publish(RegistryEvent::RuntimeEvicted(id.clone()))
                        .await;
                }
            }
        }

        Ok(())
    }
}
