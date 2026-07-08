use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::shared::criteria::SuccessCriteria;
use crate::intelligence::shared::models::MissionStatus;
use crate::runtime::object::UniversalID;
use std::collections::HashMap;

pub struct GoalUnderstandingRuntime {
    // Stores criteria for each mission.
    pub active_criteria: std::sync::Mutex<HashMap<UniversalID, Vec<SuccessCriteria>>>,
}

impl Default for GoalUnderstandingRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl GoalUnderstandingRuntime {
    pub fn new() -> Self {
        Self {
            active_criteria: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn process_event(
        &self,
        event: &MissionEvent,
        original_prompt: &str,
    ) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::IntentResolved,
            ..
        } = event
        {
            // Generate criteria based on the prompt (simulating LLM output)
            let mut criteria = Vec::new();
            if original_prompt.contains("README.md") {
                criteria.push(SuccessCriteria::FileExists {
                    path: "README.md".to_string(),
                });
                criteria.push(SuccessCriteria::FileContains {
                    path: "README.md".to_string(),
                    content: "Hello World".to_string(),
                });
            } else if original_prompt.contains("environment") {
                criteria.push(SuccessCriteria::FileExists {
                    path: "DependencyGraph.md".to_string(),
                });
                criteria.push(SuccessCriteria::FileExists {
                    path: "MissionReport.md".to_string(),
                });
            }

            self.active_criteria
                .lock()
                .unwrap()
                .insert(mission_id.clone(), criteria);

            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::IntentResolved,
                new_status: MissionStatus::GoalUnderstood,
            });
        }
        None
    }
}
