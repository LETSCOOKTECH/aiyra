use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::models::MissionStatus;

pub struct IntentResolutionRuntime;

impl Default for IntentResolutionRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl IntentResolutionRuntime {
    pub fn new() -> Self {
        Self
    }

    /// Evaluates the initial prompt. If it's a known pattern, advance to IntentResolved.
    pub fn process_event(&self, event: &MissionEvent) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::Created,
            ..
        } = event
        {
            // For now, any creation immediately resolves intent.
            // In a real agent, this calls an LLM to classify "software", "research", etc.
            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::Created,
                new_status: MissionStatus::IntentResolved,
            });
        }
        None
    }
}
