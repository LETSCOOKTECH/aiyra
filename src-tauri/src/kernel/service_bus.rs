use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
/// # Universal Service Bus
///
/// **Platform Readiness Gate — Priority 2 (Upgraded)**
///
/// The intra-platform message bus for the AIYRA Platform Kernel.
///
/// ## Change from Previous Version
/// The previous `MessageEnvelope` (4 fields) has been replaced by
/// `UniversalEnvelope` (full tracing, correlation, cancellation, priority, budget).
///
/// ## Transport Levels
/// - **Level 1 (Native)**: Direct function call — bypasses serialization.
///   Used by the Kernel's internal runtime-to-runtime dispatch.
/// - **Level 2 (Bus)**: Serialized message via Tokio broadcast channel.
///   Used for inter-runtime commands, events, and queries.
/// - **Level 3 (Network)**: Cross-node stub (reserved for future cluster mode).
///
/// ## Topic Conventions
/// - `cmd.<runtime-id>.<command-name>` — Commands
/// - `evt.<runtime-id>.<event-name>` — Events  
/// - `qry.<runtime-id>.<query-name>` — Queries
/// - `rpy.<correlation-id>` — Replies
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};

use crate::kernel::envelope::UniversalEnvelope;
use crate::kernel::universal::{RuntimeError, RuntimeId};

// ─────────────────────────────────────────────────────────────────────────────
// Transport Level
// ─────────────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum TransportLevel {
    Level1Native,
    Level2MessageBus,
    Level3Network,
}

// ─────────────────────────────────────────────────────────────────────────────
// UniversalServiceBus Trait
// ─────────────────────────────────────────────────────────────────────────────

#[async_trait]
pub trait UniversalServiceBus: Send + Sync {
    /// Level 1: Direct function calls bypassing serialization.
    /// Used by the kernel for tight runtime-to-runtime dispatch.
    async fn invoke_native(
        &self,
        target: &RuntimeId,
        method: &str,
        args: Box<dyn Any + Send + Sync>,
    ) -> Result<Box<dyn Any + Send + Sync>, RuntimeError>;

    /// Level 2: Publish an envelope to a topic on the message bus.
    async fn publish(&self, topic: &str, envelope: UniversalEnvelope) -> Result<(), RuntimeError>;

    /// Level 2: Subscribe to a topic. Returns a receiver for future envelopes.
    async fn subscribe(
        &self,
        topic: &str,
    ) -> Result<broadcast::Receiver<UniversalEnvelope>, RuntimeError>;

    /// Level 3: Network transport stub (cross-node, reserved).
    async fn send_remote(
        &self,
        node_id: &str,
        envelope: UniversalEnvelope,
    ) -> Result<(), RuntimeError>;
}

// ─────────────────────────────────────────────────────────────────────────────
// LocalServiceBus — in-process implementation
// ─────────────────────────────────────────────────────────────────────────────

/// In-process service bus backed by Tokio broadcast channels.
/// All runtimes within the same process use this bus for Level 2 communication.
pub struct LocalServiceBus {
    /// `topic → broadcast::Sender<UniversalEnvelope>`
    topics: RwLock<HashMap<String, broadcast::Sender<UniversalEnvelope>>>,
    /// Channel buffer capacity per topic.
    channel_capacity: usize,
}

impl LocalServiceBus {
    /// Create a new bus with the default channel capacity (1024 messages per topic).
    pub fn new() -> Self {
        Self::with_capacity(1024)
    }

    /// Create a new bus with a custom channel capacity.
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            topics: RwLock::new(HashMap::new()),
            channel_capacity: capacity,
        }
    }

    /// Ensure a topic channel exists. Returns the sender for the topic.
    async fn get_or_create_sender(&self, topic: &str) -> broadcast::Sender<UniversalEnvelope> {
        {
            let read = self.topics.read().await;
            if let Some(tx) = read.get(topic) {
                return tx.clone();
            }
        }
        // Topic doesn't exist — upgrade to write lock and create it.
        let mut write = self.topics.write().await;
        // Double-check after acquiring write lock (another task may have created it).
        if let Some(tx) = write.get(topic) {
            return tx.clone();
        }
        let (tx, _) = broadcast::channel(self.channel_capacity);
        write.insert(topic.to_string(), tx.clone());
        tx
    }

    /// Returns the number of active topics.
    pub async fn topic_count(&self) -> usize {
        self.topics.read().await.len()
    }
}

impl Default for LocalServiceBus {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl UniversalServiceBus for LocalServiceBus {
    async fn invoke_native(
        &self,
        target: &RuntimeId,
        _method: &str,
        _args: Box<dyn Any + Send + Sync>,
    ) -> Result<Box<dyn Any + Send + Sync>, RuntimeError> {
        // Level 1 stub — the Platform Kernel's runtime dispatch table will
        // implement this once the RuntimeRegistry v2 is complete (Phase 6).
        Err(RuntimeError::ValidationFailed(format!(
            "Native invoke not yet implemented for runtime: {}",
            target.0
        )))
    }

    async fn publish(&self, topic: &str, envelope: UniversalEnvelope) -> Result<(), RuntimeError> {
        // Reject expired envelopes before they hit the bus.
        if envelope.is_expired() {
            return Err(RuntimeError::Timeout(format!(
                "Envelope {} expired before publish on topic '{}'",
                envelope.envelope_id.0, topic
            )));
        }

        let tx = self.get_or_create_sender(topic).await;
        // `send()` returns `Err` only when there are no receivers — that's OK
        // (fire-and-forget event with no subscribers is legal).
        let _ = tx.send(envelope);
        Ok(())
    }

    async fn subscribe(
        &self,
        topic: &str,
    ) -> Result<broadcast::Receiver<UniversalEnvelope>, RuntimeError> {
        let tx = self.get_or_create_sender(topic).await;
        Ok(tx.subscribe())
    }

    async fn send_remote(
        &self,
        node_id: &str,
        _envelope: UniversalEnvelope,
    ) -> Result<(), RuntimeError> {
        // Level 3 stub — cross-node transport is reserved for the cluster runtime.
        Err(RuntimeError::ValidationFailed(format!(
            "Remote transport not configured for node: {}",
            node_id
        )))
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Shared Arc alias used by the PlatformKernel
// ─────────────────────────────────────────────────────────────────────────────

pub type SharedServiceBus = Arc<dyn UniversalServiceBus>;

pub fn create_local_bus() -> SharedServiceBus {
    Arc::new(LocalServiceBus::new())
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::envelope::{MessagePriority, UniversalEnvelope};

    fn make_envelope(source: &str, target: &str) -> UniversalEnvelope {
        UniversalEnvelope::command(source, target).build()
    }

    #[tokio::test]
    async fn test_publish_and_receive() {
        let bus = LocalServiceBus::new();
        let mut rx = bus.subscribe("cmd.test.run").await.unwrap();

        let env = make_envelope("runtime.a", "runtime.b");
        bus.publish("cmd.test.run", env.clone()).await.unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(received.source, "runtime.a");
        assert_eq!(received.target, "runtime.b");
    }

    #[tokio::test]
    async fn test_subscribe_before_publish() {
        let bus = LocalServiceBus::new();
        // Subscribe first, then publish
        let mut rx = bus.subscribe("evt.system.boot").await.unwrap();

        let env = UniversalEnvelope::event("kernel", "broadcast")
            .priority(MessagePriority::Critical)
            .build();
        bus.publish("evt.system.boot", env).await.unwrap();

        let received = rx.recv().await.unwrap();
        assert_eq!(
            received.envelope_type,
            crate::kernel::envelope::EnvelopeType::Event
        );
        assert_eq!(received.priority, MessagePriority::Critical);
    }

    #[tokio::test]
    async fn test_expired_envelope_is_rejected() {
        let bus = LocalServiceBus::new();
        let expired = UniversalEnvelope::command("a", "b")
            .deadline_ms(1) // epoch + 1ms — definitely expired
            .build();

        let result = bus.publish("cmd.test.run", expired).await;
        assert!(result.is_err(), "Expired envelope must be rejected");
    }

    #[tokio::test]
    async fn test_topic_count_increments() {
        let bus = LocalServiceBus::new();
        assert_eq!(bus.topic_count().await, 0);

        bus.subscribe("topic.one").await.unwrap();
        bus.subscribe("topic.two").await.unwrap();

        assert_eq!(bus.topic_count().await, 2);
    }

    #[tokio::test]
    async fn test_multiple_subscribers_receive_same_message() {
        let bus = LocalServiceBus::new();
        let mut rx1 = bus.subscribe("evt.shared").await.unwrap();
        let mut rx2 = bus.subscribe("evt.shared").await.unwrap();

        let env = make_envelope("publisher", "all");
        bus.publish("evt.shared", env.clone()).await.unwrap();

        let r1 = rx1.recv().await.unwrap();
        let r2 = rx2.recv().await.unwrap();

        assert_eq!(r1.envelope_id, env.envelope_id);
        assert_eq!(r2.envelope_id, env.envelope_id);
    }
}
