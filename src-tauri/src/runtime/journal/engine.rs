use crate::runtime::journal::envelope::EventEnvelope;
use crate::runtime::journal::segment::{DummySigner, JournalSegment, Signer};
use crate::runtime::object::UniversalID;
use std::sync::{Arc, RwLock};

const SEGMENT_SIZE: usize = 1000;

pub struct JournalRuntime {
    active_segment: Arc<RwLock<JournalSegment>>,
    // In a real system, segments are persisted to disk or a fast log storage
    historical_segments: Arc<RwLock<Vec<JournalSegment>>>,
    sequence_counter: Arc<RwLock<u64>>,
    last_event_hash: Arc<RwLock<String>>,
    signer: Arc<Box<dyn Signer>>,
}

impl Default for JournalRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl JournalRuntime {
    pub fn new() -> Self {
        Self {
            active_segment: Arc::new(RwLock::new(JournalSegment::new("SEG-0001".to_string(), 1))),
            historical_segments: Arc::new(RwLock::new(Vec::new())),
            sequence_counter: Arc::new(RwLock::new(1)),
            last_event_hash: Arc::new(RwLock::new(String::from("GENESIS"))),
            signer: Arc::new(Box::new(DummySigner)),
        }
    }

    /// Appends a new event payload to the journal executing standard lifecycle phases.
    #[allow(clippy::too_many_arguments)]
    pub fn append_event(
        &self,
        payload_hash: String,
        execution_seed: String,
        correlation_id: String,
        causation_id: String,
        event_type: String,
        workspace_id: UniversalID,
        mission_id: UniversalID,
    ) -> Result<EventEnvelope, anyhow::Error> {
        // 1. Validate
        self.validate_payload(&payload_hash)?;

        let mut counter = self.sequence_counter.write().unwrap();
        let mut last_hash = self.last_event_hash.write().unwrap();

        let seq = *counter;
        *counter += 1;

        // 2. Envelope
        let envelope = EventEnvelope::new(
            seq,
            last_hash.clone(),
            payload_hash,
            crate::runtime::clock::ClockRuntime::now().timestamp_millis(),
            execution_seed,
            correlation_id,
            causation_id,
            event_type,
            workspace_id,
            mission_id,
        );

        // 3. Hash Chain Update
        *last_hash = envelope.event_hash.clone();

        // 4. Append
        let mut segment = self.active_segment.write().unwrap();
        segment.append(envelope.clone());

        // 5. Checkpoint (Seal if full)
        if segment.envelopes.len() >= SEGMENT_SIZE {
            segment.seal(&**self.signer);
            let mut history = self.historical_segments.write().unwrap();
            history.push(segment.clone());

            let new_segment_id = format!("SEG-{:04}", history.len() + 1);
            *segment = JournalSegment::new(new_segment_id, *counter);
        }

        // 6. Emit Event (to reducers, which will handle 7. Notify)
        self.emit_event(&envelope);

        Ok(envelope)
    }

    fn validate_payload(&self, payload_hash: &str) -> Result<(), anyhow::Error> {
        if payload_hash.is_empty() {
            return Err(anyhow::anyhow!("Invalid payload hash"));
        }
        Ok(())
    }

    fn emit_event(&self, _envelope: &EventEnvelope) {
        // Dispatch to Reducers / EventStream
        // Note: Event sourcing reducers process this envelope to mutate runtime states
    }
}
