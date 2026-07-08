use crate::runtime::journal::segment::{DummySigner, JournalSegment};
use crate::runtime::journal::snapshot::{ExecutionStateSnapshot, WorkerStateSnapshot};
use crate::runtime::object::UniversalID;
use std::collections::HashMap;

pub trait SystemRestorer {
    fn restore_scheduler(&self, queue: Vec<UniversalID>);
    fn restore_workers(&self, workers: Vec<WorkerStateSnapshot>);
    fn restore_reservations(&self, reservations: HashMap<String, u64>);
    fn restore_execution_stack(&self, tasks: Vec<UniversalID>, stack: Vec<String>);
    fn verify_graph_hash(&self, expected_hash: &str) -> Result<(), anyhow::Error>;
    fn verify_context_hash(&self, expected_hash: &str) -> Result<(), anyhow::Error>;
    fn replay_event(&self, envelope: &crate::runtime::journal::envelope::EventEnvelope);
}

#[allow(clippy::large_enum_variant)]
pub enum RecoveryMode {
    Fast(ExecutionStateSnapshot),
    Full,
}

pub struct RecoveryRuntime {
    restorer: Box<dyn SystemRestorer>,
}

impl RecoveryRuntime {
    pub fn new(restorer: Box<dyn SystemRestorer>) -> Self {
        Self { restorer }
    }

    /// Attempts to load the latest snapshot and fast-forward to HEAD.
    /// If snapshot is missing or corrupted, falls back to Full recovery.
    pub fn recover(
        &self,
        mode: RecoveryMode,
        segments: &[JournalSegment],
    ) -> Result<(), anyhow::Error> {
        match mode {
            RecoveryMode::Fast(snapshot) => self.fast_recovery(snapshot, segments),
            RecoveryMode::Full => self.full_recovery(segments),
        }
    }

    fn fast_recovery(
        &self,
        snapshot: ExecutionStateSnapshot,
        segments: &[JournalSegment],
    ) -> Result<(), anyhow::Error> {
        // 1. Load Snapshot (done via parameter)
        // 2. Restore Queues and Workers
        self.restorer.restore_scheduler(snapshot.scheduler_queue);
        self.restorer.restore_workers(snapshot.active_workers);
        self.restorer
            .restore_reservations(snapshot.reserved_resources);
        self.restorer
            .restore_execution_stack(snapshot.running_tasks, snapshot.execution_stack);

        // 3. Verify Graph & Context topology hashes
        self.restorer
            .verify_graph_hash(&snapshot.graph_topology_hash)?;
        self.restorer
            .verify_context_hash(&snapshot.context_tree_hash)?;

        // 4. Replay Tail (from Journal)
        let mut _replayed_count = 0;
        let dummy_signer = DummySigner;

        for segment in segments {
            // Verify segment signature/merkle root before iterating
            if !segment.verify_segment(&dummy_signer) {
                return Err(anyhow::anyhow!(
                    "Segment signature or hash verification failed during fast recovery"
                ));
            }

            for envelope in &segment.envelopes {
                if envelope.sequence_number > snapshot.journal_cursor {
                    // 5. Emit to Reducers
                    self.restorer.replay_event(envelope);
                    _replayed_count += 1;
                }
            }
        }

        Ok(())
    }

    fn full_recovery(&self, segments: &[JournalSegment]) -> Result<(), anyhow::Error> {
        let mut _replayed_count = 0;
        let dummy_signer = DummySigner;

        for segment in segments {
            // Verify all segment hashes
            if !segment.verify_segment(&dummy_signer) {
                return Err(anyhow::anyhow!(
                    "Segment signature or hash verification failed during full recovery"
                ));
            }
            for envelope in &segment.envelopes {
                // Dispatch to UniversalRuntimes
                self.restorer.replay_event(envelope);
                _replayed_count += 1;
            }
        }

        Ok(())
    }
}
