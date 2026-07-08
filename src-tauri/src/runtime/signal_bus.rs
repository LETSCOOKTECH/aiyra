use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum SignalTopic {
    Telemetry,
    Metrics,
    Health,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum AiyraSignal {
    MetricValue { name: String, value: f64 },
    RuntimeHealthChanged { id: String, status: String },
    AgentPing { id: String },
}

impl fmt::Display for AiyraSignal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MetricValue { name, value } => write!(f, "MetricValue({}, {})", name, value),
            Self::RuntimeHealthChanged { id, status } => {
                write!(f, "RuntimeHealthChanged({}, {})", id, status)
            }
            Self::AgentPing { id } => write!(f, "AgentPing({})", id),
        }
    }
}

#[derive(Clone)]
#[allow(clippy::type_complexity)]
pub struct SignalBus {
    // Topic -> Partition -> Sender
    topics: Arc<RwLock<HashMap<SignalTopic, HashMap<u32, broadcast::Sender<AiyraSignal>>>>>,
}

impl Default for SignalBus {
    fn default() -> Self {
        Self::new()
    }
}

impl SignalBus {
    pub fn new() -> Self {
        Self {
            topics: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn create_topic(&self, topic: SignalTopic, partitions: u32) {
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
        topic: &SignalTopic,
        partition: u32,
    ) -> Result<broadcast::Receiver<AiyraSignal>, String> {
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
        topic: SignalTopic,
        partition: u32,
        signal: AiyraSignal,
    ) -> Result<(), String> {
        let topics = self.topics.read().await;
        if let Some(partitions) = topics.get(&topic) {
            if let Some(sender) = partitions.get(&partition) {
                let _ = sender.send(signal); // Fire-and-forget to active memory subscribers
            }
        }
        Ok(())
    }

    pub async fn emit(&self, signal: AiyraSignal) -> Result<(), String> {
        self.publish(SignalTopic::Telemetry, 0, signal).await
    }

    /// Subscribe to all telemetry signals.
    /// Returns `Err` if the Telemetry topic has not been created yet.
    /// Callers must call `initialize()` before subscribing.
    pub async fn subscribe_all(&self) -> Result<broadcast::Receiver<AiyraSignal>, String> {
        self.subscribe(&SignalTopic::Telemetry, 0).await
    }
}

pub struct SignalBusRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for SignalBusRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.signalbus")),
            dependencies: &[],
        }
    }
}

#[async_trait]
impl UniversalRuntime for SignalBusRuntime {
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
        let signal_bus = Arc::new(SignalBus::new());

        // Topics MUST be created before any subscriber calls subscribe_all().
        // This ensures the Telemetry topic always exists on partition 0.
        signal_bus.create_topic(SignalTopic::Telemetry, 4).await;
        signal_bus.create_topic(SignalTopic::Metrics, 1).await;
        signal_bus.create_topic(SignalTopic::Health, 1).await;

        container
            .register(ServiceScope::Singleton, "SignalBus", signal_bus)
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
        metrics.insert("signal_bus".to_string(), "operational".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
