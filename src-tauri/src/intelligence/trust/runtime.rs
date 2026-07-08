use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::models::MissionStatus;

pub struct TrustRuntime;

impl Default for TrustRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl TrustRuntime {
    pub fn new() -> Self {
        Self
    }

    pub fn process_event(&self, event: &MissionEvent) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::EconomicsApproved,
            ..
        } = event
        {
            // After trust, we assume Capability checks also pass for 8.1 slice
            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::EconomicsApproved,
                new_status: MissionStatus::CapabilityApproved,
            });
        }
        None
    }
}
