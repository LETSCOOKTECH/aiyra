use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::orchestrator::RuntimeState;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum Topic {
    System,
    Execution,
    Workspace,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventPriority {
    Critical,
    High,
    Normal,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum IntegrityError {
    CorruptedData(String),
    ChecksumMismatch { expected: String, actual: String },
    DuplicateSequence(u64),
    InvalidSchema(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub sequence: u64,
    pub timestamp: u64,
    pub event_data: AiyraEvent,
    pub checksum: String,
}

impl EventEnvelope {
    pub fn new(sequence: u64, event: AiyraEvent) -> Self {
        let timestamp = crate::kernel::deterministic::global_seed()
            .now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;

        let mut env = Self {
            sequence,
            timestamp,
            event_data: event,
            checksum: String::new(),
        };
        env.checksum = env.calculate_checksum();
        env
    }

    pub fn calculate_checksum(&self) -> String {
        let mut hasher = Sha256::new();
        let payload = serde_json::to_string(&self.event_data).unwrap_or_default();
        hasher.update(self.sequence.to_be_bytes());
        hasher.update(self.timestamp.to_be_bytes());
        hasher.update(payload.as_bytes());
        let result = hasher.finalize();
        result.iter().map(|b| format!("{:02x}", b)).collect()
    }

    pub fn verify_integrity(&self) -> Result<(), IntegrityError> {
        let expected = self.calculate_checksum();
        if expected != self.checksum {
            return Err(IntegrityError::ChecksumMismatch {
                expected,
                actual: self.checksum.clone(),
            });
        }

        // Basic schema validation logic based on enum
        match &self.event_data {
            AiyraEvent::WorkspaceCreated { id, name } if (id.is_empty() || name.is_empty()) => {
                return Err(IntegrityError::InvalidSchema(
                    "WorkspaceCreated missing required fields".to_string(),
                ));
            }
            // More rules can go here
            _ => {}
        }

        Ok(())
    }
}

#[async_trait]
pub trait EventStorageAdapter: Send + Sync {
    async fn append_log(
        &self,
        topic: &Topic,
        partition: u32,
        event: &EventEnvelope,
    ) -> Result<u64, String>;
    async fn read_from_offset(
        &self,
        topic: &Topic,
        partition: u32,
        offset: u64,
        limit: usize,
    ) -> Result<Vec<EventEnvelope>, String>;
    async fn commit_offset(
        &self,
        group: &str,
        topic: &Topic,
        partition: u32,
        offset: u64,
    ) -> Result<(), String>;
    async fn verify_partition(&self, topic: &Topic, partition: u32) -> Result<(), IntegrityError>;
    async fn repair_partition(&self, topic: &Topic, partition: u32) -> Result<usize, String>; // returns number of repaired/dropped events
}

pub struct InMemoryEventStorage {
    logs: RwLock<HashMap<(Topic, u32), Vec<EventEnvelope>>>,
    // Testing specific: inject failures
    pub inject_corruption_chance: f32,
}

impl Default for InMemoryEventStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl InMemoryEventStorage {
    pub fn new() -> Self {
        Self {
            logs: RwLock::new(HashMap::new()),
            inject_corruption_chance: 0.0,
        }
    }
}

#[async_trait]
impl EventStorageAdapter for InMemoryEventStorage {
    async fn append_log(
        &self,
        topic: &Topic,
        partition: u32,
        event: &EventEnvelope,
    ) -> Result<u64, String> {
        let mut logs = self.logs.write().await;
        let log = logs
            .entry((topic.clone(), partition))
            .or_insert_with(Vec::new);

        let mut event_to_store = event.clone();

        // Simulating bit-flips or corruption for qualification testing
        if self.inject_corruption_chance > 0.0 {
            // Using a simple pseudo-random for demonstration
            let time_mod = crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .subsec_micros();
            if (time_mod as f32 / 1_000_000.0) < self.inject_corruption_chance {
                // Flip a bit in the checksum to corrupt it
                event_to_store.checksum = "corrupted_hash".to_string();
            }
        }

        log.push(event_to_store);
        Ok((log.len() - 1) as u64)
    }

    async fn read_from_offset(
        &self,
        topic: &Topic,
        partition: u32,
        offset: u64,
        limit: usize,
    ) -> Result<Vec<EventEnvelope>, String> {
        let logs = self.logs.read().await;
        if let Some(log) = logs.get(&(topic.clone(), partition)) {
            let start = offset as usize;
            let end = std::cmp::min(start + limit, log.len());
            if start < log.len() {
                return Ok(log[start..end].to_vec());
            }
        }
        Ok(vec![])
    }

    async fn commit_offset(
        &self,
        _group: &str,
        _topic: &Topic,
        _partition: u32,
        _offset: u64,
    ) -> Result<(), String> {
        Ok(())
    }

    async fn verify_partition(&self, topic: &Topic, partition: u32) -> Result<(), IntegrityError> {
        let logs = self.logs.read().await;
        if let Some(log) = logs.get(&(topic.clone(), partition)) {
            let mut last_seq = None;
            for env in log {
                // 1. Check sum & schema validation
                env.verify_integrity()?;

                // 2. Duplicate page/sequence validation
                if let Some(seq) = last_seq {
                    if env.sequence <= seq {
                        return Err(IntegrityError::DuplicateSequence(env.sequence));
                    }
                }
                last_seq = Some(env.sequence);
            }
        }
        Ok(())
    }

    async fn repair_partition(&self, topic: &Topic, partition: u32) -> Result<usize, String> {
        let mut logs = self.logs.write().await;
        let mut dropped = 0;
        if let Some(log) = logs.get_mut(&(topic.clone(), partition)) {
            let original_len = log.len();
            // Retain only uncorrupted valid events and strictly monotonic sequences
            let mut valid = Vec::new();
            let mut expected_seq = None;

            for env in log.drain(..) {
                if env.verify_integrity().is_ok() {
                    let seq_valid = match expected_seq {
                        Some(seq) => env.sequence > seq,
                        None => true,
                    };
                    if seq_valid {
                        expected_seq = Some(env.sequence);
                        valid.push(env);
                    }
                }
            }
            dropped = original_len - valid.len();
            *log = valid;
        }
        Ok(dropped)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum AiyraEvent {
    WorkspaceCreated {
        id: String,
        name: String,
    },
    WorkspaceOpened {
        id: String,
    },
    WorkspaceClosed {
        id: String,
    },
    WorkspaceLocked {
        id: String,
        pid: u32,
    },
    WorkspaceError {
        id: String,
        code: String,
        message: String,
    },
    StateTransitioned {
        state: RuntimeState,
    },
    ArtifactCreated {
        id: String,
    },
    ArtifactUpdated {
        id: String,
    },
    SpanStarted {
        id: String,
        name: String,
    },
    SpanEnded {
        id: String,
        status: String,
    },
    // More events will be added here (ToolExecuted, TraceAdded, etc.)
}

impl fmt::Display for AiyraEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WorkspaceCreated { id, name } => write!(f, "WorkspaceCreated({}, {})", id, name),
            Self::WorkspaceOpened { id } => write!(f, "WorkspaceOpened({:?})", id),
            Self::WorkspaceClosed { id } => write!(f, "WorkspaceClosed({:?})", id),
            Self::WorkspaceLocked { id, pid } => write!(f, "WorkspaceLocked({}, pid:{})", id, pid),
            Self::WorkspaceError { id, code, message } => {
                write!(f, "WorkspaceError({}, {}, {})", id, code, message)
            }
            Self::StateTransitioned { state } => write!(f, "StateTransitioned({:?})", state),
            Self::ArtifactCreated { id } => write!(f, "ArtifactCreated({})", id),
            Self::ArtifactUpdated { id } => write!(f, "ArtifactUpdated({})", id),
            Self::SpanStarted { id, name } => write!(f, "SpanStarted({}, {})", id, name),
            Self::SpanEnded { id, status } => write!(f, "SpanEnded({}, {})", id, status),
        }
    }
}

#[derive(Clone)]
#[allow(clippy::type_complexity)]
pub struct EventStream {
    // Topic -> Partition -> Sender
    topics: Arc<RwLock<HashMap<Topic, HashMap<u32, broadcast::Sender<AiyraEvent>>>>>,
    storage: Arc<dyn EventStorageAdapter>,
}

impl EventStream {
    pub fn new(storage: Arc<dyn EventStorageAdapter>) -> Self {
        Self {
            topics: Arc::new(RwLock::new(HashMap::new())),
            storage,
        }
    }

    pub async fn create_topic(&self, topic: Topic, partitions: u32) {
        let mut topics = self.topics.write().await;
        let mut partition_map = HashMap::new();
        for p in 0..partitions {
            let (sender, _) = broadcast::channel(1024);
            partition_map.insert(p, sender);
        }
        topics.insert(topic, partition_map);
    }

    pub async fn subscribe(
        &self,
        topic: &Topic,
        partition: u32,
    ) -> Result<broadcast::Receiver<AiyraEvent>, String> {
        let topics = self.topics.read().await;
        if let Some(partitions) = topics.get(topic) {
            if let Some(sender) = partitions.get(&partition) {
                return Ok(sender.subscribe());
            }
        }
        Err("Topic or partition not found".to_string())
    }

    pub async fn publish(
        &self,
        _priority: EventPriority,
        topic: Topic,
        partition: u32,
        event: AiyraEvent,
    ) -> Result<u64, String> {
        // Wrap in envelope with monotonic sequence and checksum
        // A real system would coordinate global sequence here or per-partition sequence
        let env = EventEnvelope::new(0, event.clone()); // 0 is placeholder for sequence id

        // Append to durable log first
        let offset = self.storage.append_log(&topic, partition, &env).await?;

        let topics = self.topics.read().await;
        if let Some(partitions) = topics.get(&topic) {
            if let Some(sender) = partitions.get(&partition) {
                let _ = sender.send(event); // Fire-and-forget to active memory subscribers
            }
        }
        Ok(offset)
    }

    pub fn emit(&self, event: AiyraEvent) {
        let bus = self.clone();
        tokio::spawn(async move {
            let _ = bus
                .publish(EventPriority::Normal, Topic::System, 0, event)
                .await;
        });
    }

    pub async fn subscribe_all(&self) -> broadcast::Receiver<AiyraEvent> {
        self.subscribe(&Topic::System, 0).await.unwrap()
    }
}

pub struct EventStreamRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for EventStreamRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for EventStreamRuntime {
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
        // In the future this resolves a real RocksDB/Kafka adapter, for now InMemory
        let storage = Arc::new(InMemoryEventStorage {
            logs: RwLock::new(HashMap::new()),
            inject_corruption_chance: 0.0,
        });
        let event_stream = Arc::new(EventStream::new(storage));

        event_stream.create_topic(Topic::System, 1).await;
        event_stream.create_topic(Topic::Execution, 4).await;
        event_stream.create_topic(Topic::Workspace, 1).await;

        container
            .register(ServiceScope::Singleton, "EventStream", event_stream)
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
        metrics.insert("event_stream".to_string(), "operational".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_journal_integrity_qualification() {
        let storage = InMemoryEventStorage::new();
        let topic = Topic::Execution;
        let partition = 0;

        let valid_event = AiyraEvent::WorkspaceCreated {
            id: "ws-1".to_string(),
            name: "test-workspace".to_string(),
        };

        // 1. Valid append
        let env1 = EventEnvelope::new(1, valid_event.clone());
        storage.append_log(&topic, partition, &env1).await.unwrap();

        // Check integrity (should be Ok)
        assert!(storage.verify_partition(&topic, partition).await.is_ok());

        // 2. Duplicate Sequence append
        let env2 = EventEnvelope::new(1, valid_event.clone()); // Duplicate seq
        storage.append_log(&topic, partition, &env2).await.unwrap();

        let res = storage.verify_partition(&topic, partition).await;
        assert!(matches!(res, Err(IntegrityError::DuplicateSequence(1))));

        // 3. Repair partition
        let dropped = storage.repair_partition(&topic, partition).await.unwrap();
        assert_eq!(dropped, 1); // Dropped the duplicate

        assert!(storage.verify_partition(&topic, partition).await.is_ok());

        // 4. Bit flip corruption
        let mut env3 = EventEnvelope::new(2, valid_event.clone());
        env3.checksum = "invalid_hash".to_string(); // Corrupted bit
        storage.append_log(&topic, partition, &env3).await.unwrap();

        let res2 = storage.verify_partition(&topic, partition).await;
        assert!(matches!(res2, Err(IntegrityError::ChecksumMismatch { .. })));

        // Repair again
        let dropped2 = storage.repair_partition(&topic, partition).await.unwrap();
        assert_eq!(dropped2, 1);

        // 5. Invalid Schema detection
        let invalid_schema = AiyraEvent::WorkspaceCreated {
            id: "".to_string(),
            name: "".to_string(),
        };
        let env4 = EventEnvelope::new(3, invalid_schema);
        storage.append_log(&topic, partition, &env4).await.unwrap();

        let res3 = storage.verify_partition(&topic, partition).await;
        assert!(matches!(res3, Err(IntegrityError::InvalidSchema(_))));
    }
}
