use crate::intelligence::shared::models::MissionStatus;
use crate::runtime::object::UniversalID;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MissionEvent {
    MissionCreated {
        mission_id: UniversalID,
        prompt: String,
    },
    MissionStatusChanged {
        mission_id: UniversalID,
        old_status: MissionStatus,
        new_status: MissionStatus,
    },
}
