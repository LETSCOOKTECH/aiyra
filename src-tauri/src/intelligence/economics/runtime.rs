use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::models::MissionStatus;

pub struct EconomicsRuntime;

impl Default for EconomicsRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl EconomicsRuntime {
    pub fn new() -> Self {
        Self
    }

    pub fn process_event(&self, event: &MissionEvent) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::DecisionApproved,
            ..
        } = event
        {
            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::DecisionApproved,
                new_status: MissionStatus::EconomicsApproved,
            });
        }
        None
    }
}
