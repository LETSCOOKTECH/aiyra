use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Span {
    pub span_id: String,
    pub parent_span_id: Option<String>,
    pub trace_id: String,
    pub name: String,
    pub start_time: i64,
    pub end_time: Option<i64>,
    pub attributes: HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trace {
    pub trace_id: String,
    pub spans: Vec<Span>,
}

pub struct TraceRuntime {
    active_traces: std::sync::Arc<std::sync::RwLock<HashMap<String, Trace>>>,
    execution_seed: String,
    span_counter: AtomicU64,
}

impl TraceRuntime {
    pub fn new(execution_seed: String) -> Self {
        Self {
            active_traces: std::sync::Arc::new(std::sync::RwLock::new(HashMap::new())),
            execution_seed,
            span_counter: AtomicU64::new(1),
        }
    }

    pub fn start_span(&self, trace_id: &str, parent_span_id: Option<String>, name: &str) -> Span {
        let count = self.span_counter.fetch_add(1, Ordering::SeqCst);

        // Generate deterministic span ID
        let mut hasher = Sha256::new();
        hasher.update(self.execution_seed.as_bytes());
        hasher.update(trace_id.as_bytes());
        hasher.update(count.to_be_bytes());
        let span_id = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();

        let span = Span {
            span_id,
            parent_span_id,
            trace_id: trace_id.to_string(),
            name: name.to_string(),
            start_time: crate::runtime::clock::ClockRuntime::now().timestamp_millis(),
            end_time: None,
            attributes: HashMap::new(),
        };

        let mut traces = self.active_traces.write().unwrap();
        let trace = traces.entry(trace_id.to_string()).or_insert_with(|| Trace {
            trace_id: trace_id.to_string(),
            spans: Vec::new(),
        });

        trace.spans.push(span.clone());
        span
    }

    pub fn end_span(&self, trace_id: &str, span_id: &str) {
        let mut traces = self.active_traces.write().unwrap();
        if let Some(trace) = traces.get_mut(trace_id) {
            if let Some(span) = trace.spans.iter_mut().find(|s| s.span_id == span_id) {
                span.end_time = Some(crate::runtime::clock::ClockRuntime::now().timestamp_millis());
            }
        }
    }
}
