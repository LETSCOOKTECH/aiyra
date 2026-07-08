use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::models::MissionStatus;
use crate::runtime::object::query::QueryService;
use crate::runtime::object::UniversalID;
use std::collections::HashMap;
use std::sync::Arc;

pub struct ReportingRuntime {
    pub timeline: std::sync::Mutex<HashMap<UniversalID, Vec<MissionEvent>>>,
    pub query_service: Option<Arc<QueryService>>,
}

impl ReportingRuntime {
    pub fn new(query_service: Option<Arc<QueryService>>) -> Self {
        Self {
            timeline: std::sync::Mutex::new(HashMap::new()),
            query_service,
        }
    }

    pub fn record_event(&self, event: &MissionEvent) {
        match event {
            MissionEvent::MissionCreated { mission_id, .. } => {
                let mut lines = self.timeline.lock().unwrap();
                lines
                    .entry(mission_id.clone())
                    .or_default()
                    .push(event.clone());
            }
            MissionEvent::MissionStatusChanged { mission_id, .. } => {
                let mut lines = self.timeline.lock().unwrap();
                lines
                    .entry(mission_id.clone())
                    .or_default()
                    .push(event.clone());
            }
        }
    }

    pub fn process_event(&self, event: &MissionEvent) -> Option<MissionEvent> {
        self.record_event(event);

        // This runtime just records, it doesn't emit loop transitions directly.
        // But for 8.1 slice, ArtifactsGenerating -> MemoryUpdating
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::VerificationPassed,
            ..
        } = event
        {
            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::VerificationPassed,
                new_status: MissionStatus::ArtifactsGenerating,
            });
        }

        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::ArtifactsGenerating,
            ..
        } = event
        {
            // In a real implementation, this would async query the KnowledgeGraph and run it through a TemplateEngine
            // For now, we simulate the TemplateEngine rendering by logging the action.
            if let Some(ref _qs) = self.query_service {
                println!("[ReportingRuntime] Using QueryEngine to fetch KnowledgeGraph data.");
                println!("[ReportingRuntime] Rendering output via TemplateEngine...");
            }
            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::ArtifactsGenerating,
                new_status: MissionStatus::MemoryUpdating,
            });
        }

        None
    }
}
