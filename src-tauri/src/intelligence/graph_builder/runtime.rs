use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::planning::factory::ExecutableTask;
use crate::intelligence::shared::models::MissionStatus;
use crate::runtime::object::UniversalID;
use std::collections::HashMap;

pub struct GraphBuilderRuntime {
    pub active_graphs: std::sync::Mutex<HashMap<UniversalID, Vec<ExecutableTask>>>,
}

impl Default for GraphBuilderRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphBuilderRuntime {
    pub fn new() -> Self {
        Self {
            active_graphs: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn process_event(
        &self,
        event: &MissionEvent,
        tasks: Vec<ExecutableTask>,
    ) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::CapabilityApproved,
            ..
        } = event
        {
            self.active_graphs
                .lock()
                .unwrap()
                .insert(mission_id.clone(), tasks);

            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::CapabilityApproved,
                new_status: MissionStatus::GraphBuilt,
            });
        }
        None
    }
}
