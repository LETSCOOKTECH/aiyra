/// # UniversalEnvelope
///
/// **Platform Readiness Gate — Priority 2**
///
/// The immutable communication contract for every message on the AIYRA Service Bus.
///
/// ## Why This Exists
/// Without a rich envelope, multi-agent workflows become undebuggable:
/// - No way to correlate a tool failure back to the mission that caused it
/// - No way to cancel a chain of work with a single token
/// - No way to enforce budget limits across a workflow
/// - No way to reconstruct the audit trail: Mission → Decision → Workflow → Tool → Artifact
///
/// ## Design Principles
/// 1. Every message is a `UniversalEnvelope`. There is no other message type on the bus.
/// 2. Every envelope carries full distributed tracing context (W3C TraceContext compatible).
/// 3. Cancellation propagates via `cancellation_token` — any runtime can check this.
/// 4. Budget enforcement: the `budget` field prevents runaway cost from any single mission.
/// 5. Schema versioning: `schema_version` allows the bus to route messages to the correct
///    deserializer even when runtime versions differ.
use serde::{Deserialize, Serialize};
use std::time::{SystemTime, UNIX_EPOCH};

// ─────────────────────────────────────────────────────────────────────────────
// ID Types
// ─────────────────────────────────────────────────────────────────────────────

/// Universally unique identifier for a single envelope.
/// Uses a 128-bit value represented as a hex string for zero-dependency portability.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct EnvelopeId(pub String);

impl EnvelopeId {
    /// Generate a new unique ID using a deterministic timestamp + counter mix.
    /// In production, replace with a UUID v7 (time-ordered) via the `uuid` crate.
    pub fn new() -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        Self(format!("{:016x}{:016x}", ts, seq))
    }
}

impl Default for EnvelopeId {
    fn default() -> Self {
        Self::new()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Envelope Type
// ─────────────────────────────────────────────────────────────────────────────

/// The kind of message carried by a `UniversalEnvelope`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvelopeType {
    /// A command that requests an action (has exactly one handler).
    Command,
    /// An event that records something that happened (has zero or many handlers).
    Event,
    /// A query that requests information without side effects.
    Query,
    /// A reply to a previous `Command` or `Query`.
    Reply,
    /// A streaming chunk within a long-running operation.
    Stream,
}

// ─────────────────────────────────────────────────────────────────────────────
// Priority
// ─────────────────────────────────────────────────────────────────────────────

/// Message priority for the service bus dispatcher.
/// Higher priority messages are dequeued before lower priority messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum MessagePriority {
    /// System-critical: crash recovery, health checks, kernel signals.
    Critical = 0,
    /// High: mission-critical paths where latency matters.
    High = 1,
    /// Normal: standard mission workflow operations.
    #[default]
    Normal = 2,
    /// Low: non-urgent background operations.
    Low = 3,
    /// Background: indexing, telemetry, cleanup tasks.
    Background = 4,
}

// ─────────────────────────────────────────────────────────────────────────────
// Retry Policy
// ─────────────────────────────────────────────────────────────────────────────

/// Controls how the bus retries failed message delivery.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryPolicy {
    /// Maximum number of delivery attempts (0 = no retries).
    pub max_attempts: u32,
    /// Initial backoff delay in milliseconds.
    pub initial_backoff_ms: u64,
    /// Backoff multiplier applied after each failed attempt (exponential backoff).
    pub backoff_multiplier: f32,
    /// Maximum backoff cap in milliseconds.
    pub max_backoff_ms: u64,
    /// Whether to add random jitter to backoff (prevents thundering herd).
    pub jitter: bool,
}

impl RetryPolicy {
    /// No retries — fail immediately on first error.
    pub fn none() -> Self {
        Self {
            max_attempts: 0,
            initial_backoff_ms: 0,
            backoff_multiplier: 1.0,
            max_backoff_ms: 0,
            jitter: false,
        }
    }

    /// Standard 3-retry exponential backoff: 100ms → 200ms → 400ms.
    pub fn standard() -> Self {
        Self {
            max_attempts: 3,
            initial_backoff_ms: 100,
            backoff_multiplier: 2.0,
            max_backoff_ms: 5_000,
            jitter: true,
        }
    }

    /// Aggressive retry for idempotent operations.
    pub fn aggressive() -> Self {
        Self {
            max_attempts: 5,
            initial_backoff_ms: 50,
            backoff_multiplier: 1.5,
            max_backoff_ms: 2_000,
            jitter: true,
        }
    }
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self::none()
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Budget
// ─────────────────────────────────────────────────────────────────────────────

/// Execution budget attached to a message.
/// Prevents any single mission or tool from exhausting platform resources.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnvelopeBudget {
    /// Maximum tokens this operation may consume (model inference budget).
    pub max_tokens: Option<u64>,
    /// Maximum cost in microdollars (1 USD = 1_000_000 microdollars).
    pub max_cost_microdollars: Option<u64>,
    /// Maximum wall-clock time allowed for this operation (milliseconds).
    pub max_duration_ms: Option<u64>,
    /// Maximum memory this operation may allocate (bytes).
    pub max_memory_bytes: Option<u64>,
}

impl EnvelopeBudget {
    /// Unlimited budget — use only for system-internal messages.
    pub fn unlimited() -> Self {
        Self {
            max_tokens: None,
            max_cost_microdollars: None,
            max_duration_ms: None,
            max_memory_bytes: None,
        }
    }

    /// Reasonable defaults for a single AI operation.
    pub fn standard_ai_op() -> Self {
        Self {
            max_tokens: Some(4096),
            max_cost_microdollars: Some(10_000),       // $0.01
            max_duration_ms: Some(30_000),             // 30 seconds
            max_memory_bytes: Some(512 * 1024 * 1024), // 512 MB
        }
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Universal Envelope
// ─────────────────────────────────────────────────────────────────────────────

/// The single message contract for all communication on the AIYRA Service Bus.
///
/// Every `Command`, `Event`, `Query`, `Reply`, and `Stream` chunk is wrapped
/// in a `UniversalEnvelope`. No other message types exist on the bus.
///
/// ## Tracing Compatibility
/// The `trace_id` / `span_id` / `parent_span_id` fields are compatible with
/// W3C TraceContext (traceparent header) and OpenTelemetry span context,
/// enabling future integration with Jaeger, Tempo, or OTLP collectors.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversalEnvelope {
    // ── Identity ──────────────────────────────────────────────────────────
    /// Unique ID for this specific envelope instance.
    pub envelope_id: EnvelopeId,
    /// Links related envelopes in a request/response chain.
    pub correlation_id: EnvelopeId,
    /// The mission this envelope belongs to (if any).
    pub mission_id: Option<String>,
    /// Distributed trace root — same across all hops for one user operation.
    pub trace_id: EnvelopeId,
    /// Span for this specific hop.
    pub span_id: EnvelopeId,
    /// Parent span from which this hop was initiated.
    pub parent_span_id: Option<EnvelopeId>,

    // ── Type & Routing ────────────────────────────────────────────────────
    /// What kind of message this is.
    pub envelope_type: EnvelopeType,
    /// Runtime ID of the originating runtime.
    pub source: String,
    /// Runtime ID or topic of the target.
    pub target: String,

    // ── Temporal ─────────────────────────────────────────────────────────
    /// Wall-clock creation time (Unix ms).
    pub created_at_ms: u64,
    /// Lamport logical clock for total ordering across distributed runtimes.
    pub logical_clock: u64,
    /// Absolute deadline: if processing hasn't started by this time, cancel.
    /// Unix ms. `None` means no deadline.
    pub deadline_ms: Option<u64>,

    // ── Authorization ─────────────────────────────────────────────────────
    /// Identity of the caller (mission ID, user ID, or system ID).
    pub requester: String,
    /// Capabilities required to process this message.
    pub required_capabilities: Vec<String>,
    /// Permissions granted for this operation.
    pub granted_permissions: Vec<String>,

    // ── Execution Policy ─────────────────────────────────────────────────
    /// Message priority for bus dispatching.
    pub priority: MessagePriority,
    /// Retry policy for failed delivery.
    pub retry_policy: RetryPolicy,
    /// Resource and cost budget for this operation.
    pub budget: EnvelopeBudget,
    /// Cancellation token. Any runtime holding this token can signal cancellation
    /// by setting the corresponding entry in the CancellationRegistry.
    /// `None` means non-cancellable.
    pub cancellation_token: Option<String>,

    // ── Payload ───────────────────────────────────────────────────────────
    /// Schema version for the payload (enables version negotiation on the bus).
    pub schema_version: String,
    /// Content-type of the payload bytes (e.g. "application/json", "application/msgpack").
    pub content_type: String,
    /// The raw message payload.
    pub payload: Vec<u8>,
}

impl UniversalEnvelope {
    fn now_ms() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis() as u64
    }

    // ─────────────────────────────────────────────────────────────────────
    // Typed constructors
    // ─────────────────────────────────────────────────────────────────────

    /// Create a new `Command` envelope with sensible defaults.
    pub fn command(source: impl Into<String>, target: impl Into<String>) -> EnvelopeBuilder {
        EnvelopeBuilder::new(EnvelopeType::Command, source.into(), target.into())
    }

    /// Create a new `Event` envelope with sensible defaults.
    pub fn event(source: impl Into<String>, target: impl Into<String>) -> EnvelopeBuilder {
        EnvelopeBuilder::new(EnvelopeType::Event, source.into(), target.into())
    }

    /// Create a new `Query` envelope with sensible defaults.
    pub fn query(source: impl Into<String>, target: impl Into<String>) -> EnvelopeBuilder {
        EnvelopeBuilder::new(EnvelopeType::Query, source.into(), target.into())
    }

    /// Create a reply to an existing envelope (inherits correlation and trace IDs).
    pub fn reply_to(original: &UniversalEnvelope, source: impl Into<String>) -> EnvelopeBuilder {
        EnvelopeBuilder::new(EnvelopeType::Reply, source.into(), original.source.clone())
            .correlation_id(original.correlation_id.clone())
            .trace_id(original.trace_id.clone())
            .parent_span_id(original.span_id.clone())
            .mission_id_opt(original.mission_id.clone())
    }

    /// Returns true if this envelope has passed its deadline.
    pub fn is_expired(&self) -> bool {
        if let Some(deadline) = self.deadline_ms {
            Self::now_ms() > deadline
        } else {
            false
        }
    }

    /// Returns the age of this envelope in milliseconds.
    pub fn age_ms(&self) -> u64 {
        Self::now_ms().saturating_sub(self.created_at_ms)
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Builder
// ─────────────────────────────────────────────────────────────────────────────

/// Fluent builder for `UniversalEnvelope`.
pub struct EnvelopeBuilder {
    inner: UniversalEnvelope,
}

impl EnvelopeBuilder {
    fn new(envelope_type: EnvelopeType, source: String, target: String) -> Self {
        let id = EnvelopeId::new();
        Self {
            inner: UniversalEnvelope {
                envelope_id: id.clone(),
                correlation_id: id.clone(),
                mission_id: None,
                trace_id: id.clone(),
                span_id: EnvelopeId::new(),
                parent_span_id: None,
                envelope_type,
                source,
                target,
                created_at_ms: UniversalEnvelope::now_ms(),
                logical_clock: 0,
                deadline_ms: None,
                requester: "system".to_string(),
                required_capabilities: Vec::new(),
                granted_permissions: Vec::new(),
                priority: MessagePriority::Normal,
                retry_policy: RetryPolicy::none(),
                budget: EnvelopeBudget::unlimited(),
                cancellation_token: None,
                schema_version: "v1".to_string(),
                content_type: "application/json".to_string(),
                payload: Vec::new(),
            },
        }
    }

    pub fn mission_id(mut self, id: impl Into<String>) -> Self {
        self.inner.mission_id = Some(id.into());
        self
    }

    fn mission_id_opt(mut self, id: Option<String>) -> Self {
        self.inner.mission_id = id;
        self
    }

    pub fn correlation_id(mut self, id: EnvelopeId) -> Self {
        self.inner.correlation_id = id;
        self
    }

    pub fn trace_id(mut self, id: EnvelopeId) -> Self {
        self.inner.trace_id = id;
        self
    }

    pub fn parent_span_id(mut self, id: EnvelopeId) -> Self {
        self.inner.parent_span_id = Some(id);
        self
    }

    pub fn priority(mut self, p: MessagePriority) -> Self {
        self.inner.priority = p;
        self
    }

    pub fn retry(mut self, policy: RetryPolicy) -> Self {
        self.inner.retry_policy = policy;
        self
    }

    pub fn budget(mut self, budget: EnvelopeBudget) -> Self {
        self.inner.budget = budget;
        self
    }

    pub fn deadline_ms(mut self, ms: u64) -> Self {
        self.inner.deadline_ms = Some(ms);
        self
    }

    pub fn cancellation_token(mut self, token: impl Into<String>) -> Self {
        self.inner.cancellation_token = Some(token.into());
        self
    }

    pub fn requester(mut self, requester: impl Into<String>) -> Self {
        self.inner.requester = requester.into();
        self
    }

    pub fn capabilities(mut self, caps: Vec<String>) -> Self {
        self.inner.required_capabilities = caps;
        self
    }

    pub fn permissions(mut self, perms: Vec<String>) -> Self {
        self.inner.granted_permissions = perms;
        self
    }

    pub fn logical_clock(mut self, clock: u64) -> Self {
        self.inner.logical_clock = clock;
        self
    }

    pub fn payload(mut self, payload: Vec<u8>) -> Self {
        self.inner.payload = payload;
        self
    }

    pub fn payload_json(mut self, json: &impl serde::Serialize) -> Self {
        if let Ok(bytes) = serde_json::to_vec(json) {
            self.inner.payload = bytes;
            self.inner.content_type = "application/json".to_string();
        }
        self
    }

    pub fn schema_version(mut self, version: impl Into<String>) -> Self {
        self.inner.schema_version = version.into();
        self
    }

    /// Finalize and return the envelope.
    pub fn build(self) -> UniversalEnvelope {
        self.inner
    }
}

// ─────────────────────────────────────────────────────────────────────────────
// Tests
// ─────────────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_builder_defaults() {
        let env = UniversalEnvelope::command("runtime.a", "runtime.b").build();
        assert_eq!(env.envelope_type, EnvelopeType::Command);
        assert_eq!(env.source, "runtime.a");
        assert_eq!(env.target, "runtime.b");
        assert_eq!(env.priority, MessagePriority::Normal);
        assert!(!env.envelope_id.0.is_empty());
        // By default correlation_id == envelope_id
        assert_eq!(env.correlation_id, env.envelope_id);
    }

    #[test]
    fn test_reply_to_inherits_trace() {
        let original = UniversalEnvelope::command("a", "b")
            .mission_id("mission-123")
            .build();

        let reply = UniversalEnvelope::reply_to(&original, "b").build();

        assert_eq!(reply.envelope_type, EnvelopeType::Reply);
        assert_eq!(reply.trace_id, original.trace_id);
        assert_eq!(reply.correlation_id, original.correlation_id);
        assert_eq!(reply.parent_span_id, Some(original.span_id));
        assert_eq!(reply.mission_id, Some("mission-123".to_string()));
    }

    #[test]
    fn test_deadline_expiry() {
        let past_ms = UniversalEnvelope::command("a", "b")
            .deadline_ms(1) // 1ms from epoch — already expired
            .build();
        assert!(past_ms.is_expired());

        let future_ms = UniversalEnvelope::command("a", "b")
            .deadline_ms(u64::MAX)
            .build();
        assert!(!future_ms.is_expired());
    }

    #[test]
    fn test_no_deadline_never_expires() {
        let env = UniversalEnvelope::command("a", "b").build();
        assert!(!env.is_expired());
    }

    #[test]
    fn test_cancellation_token_set() {
        let env = UniversalEnvelope::command("a", "b")
            .cancellation_token("mission-abc-cancel")
            .build();
        assert_eq!(
            env.cancellation_token,
            Some("mission-abc-cancel".to_string())
        );
    }

    #[test]
    fn test_retry_policy_standard() {
        let policy = RetryPolicy::standard();
        assert_eq!(policy.max_attempts, 3);
        assert!(policy.jitter);
    }

    #[test]
    fn test_envelope_id_uniqueness() {
        let a = EnvelopeId::new();
        let b = EnvelopeId::new();
        assert_ne!(a, b, "envelope IDs must be unique");
    }

    #[test]
    fn test_payload_json_serialization() {
        #[derive(serde::Serialize, serde::Deserialize, PartialEq, Debug)]
        struct Payload {
            key: String,
        }

        let p = Payload { key: "test".into() };
        let env = UniversalEnvelope::command("a", "b")
            .payload_json(&p)
            .build();

        assert!(!env.payload.is_empty());
        assert_eq!(env.content_type, "application/json");

        let decoded: Payload = serde_json::from_slice(&env.payload).unwrap();
        assert_eq!(decoded, p);
    }
}
