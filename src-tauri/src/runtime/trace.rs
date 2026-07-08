use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::event_stream::{AiyraEvent, EventStream};
use crate::runtime::storage::{TraceStorage, TraceStorageImpl};
use crate::runtime::types::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpanStatus {
    Ok,
    Error(String),
    InProgress,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TraceEvent {
    pub span_id: SpanId,
    pub timestamp: DateTime<Utc>,
    pub message: String,
    pub metadata: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Span {
    pub id: SpanId,
    pub execution_id: ExecutionId,
    pub name: String,
    pub status: SpanStatus,
    pub events: Vec<TraceEvent>,
    pub created_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub execution_id: ExecutionId,
    pub spans: Vec<Span>,
}

pub struct TraceService {
    storage: Arc<TraceStorageImpl>,
    event_stream: Arc<EventStream>,
}

impl TraceService {
    pub fn new(storage: Arc<TraceStorageImpl>, event_stream: Arc<EventStream>) -> Self {
        Self {
            storage,
            event_stream,
        }
    }

    pub async fn start_span(
        &self,
        execution_id: ExecutionId,
        name: &str,
    ) -> Result<SpanId, String> {
        let span_id = SpanId::new();
        let span = Span {
            id: span_id.clone(),
            execution_id,
            name: name.to_string(),
            status: SpanStatus::InProgress,
            events: vec![],
            created_at: crate::runtime::clock::ClockRuntime::now(),
            ended_at: None,
        };

        // For now, serialize and log span start
        let serialized =
            serde_json::to_string(&span).map_err(|e| format!("Serialization error: {}", e))?;
        self.storage.log_trace(&serialized).await?;

        self.event_stream.emit(AiyraEvent::SpanStarted {
            id: span_id.0.to_string(),
            name: name.to_string(),
        });

        Ok(span_id)
    }

    pub async fn log_event(
        &self,
        span_id: SpanId,
        message: &str,
        metadata: HashMap<String, String>,
    ) -> Result<(), String> {
        let event = TraceEvent {
            span_id,
            timestamp: crate::runtime::clock::ClockRuntime::now(),
            message: message.to_string(),
            metadata,
        };

        let serialized =
            serde_json::to_string(&event).map_err(|e| format!("Serialization error: {}", e))?;
        self.storage.log_trace(&serialized).await?;

        Ok(())
    }

    pub async fn end_span(&self, span_id: SpanId, status: SpanStatus) -> Result<(), String> {
        let serialized =
            serde_json::to_string(&status).map_err(|e| format!("Serialization error: {}", e))?;
        self.storage.log_trace(&serialized).await?;

        self.event_stream.emit(AiyraEvent::SpanEnded {
            id: span_id.0.to_string(),
            status: format!("{:?}", status),
        });

        Ok(())
    }
}

pub struct TraceRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for TraceRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.trace")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for TraceRuntime {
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
        let storage = container
            .resolve::<TraceStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;
        let event_stream = container
            .resolve::<EventStream>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(TraceService::new(storage, event_stream));

        container
            .register(ServiceScope::Singleton, "TraceService", service)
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
        let mut metrics = HashMap::new();
        metrics.insert("trace_logging".to_string(), "operational".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
