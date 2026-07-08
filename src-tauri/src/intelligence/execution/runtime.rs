use crate::intelligence::mission::events::MissionEvent;
use crate::intelligence::planning::factory::ExecutableTask;
use crate::intelligence::shared::models::MissionStatus;
use crate::intelligence::shared::runtime::{Worker, WorkerResult};
use crate::runtime::object::UniversalID;
use std::collections::HashMap;

pub struct ExecutionCoordinator {
    workers: HashMap<String, Box<dyn Worker>>,
    pub results: std::sync::Mutex<HashMap<UniversalID, Vec<WorkerResult>>>,
}

impl Default for ExecutionCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecutionCoordinator {
    pub fn new() -> Self {
        Self {
            workers: HashMap::new(),
            results: std::sync::Mutex::new(HashMap::new()),
        }
    }

    pub fn register_worker(&mut self, name: &str, worker: Box<dyn Worker>) {
        self.workers.insert(name.to_string(), worker);
    }

    pub async fn process_event(
        &self,
        event: &MissionEvent,
        tasks: Vec<ExecutableTask>,
    ) -> Option<MissionEvent> {
        if let MissionEvent::MissionStatusChanged {
            mission_id,
            new_status: MissionStatus::GraphBuilt,
            ..
        } = event
        {
            let mut mission_results = Vec::new();

            // Execute the tasks synchronously for the 8.1 slice.
            for task in tasks {
                if let Some(worker) = self.workers.get(&task.task_type) {
                    if let Ok(result) = worker.execute(task.payload.clone()).await {
                        mission_results.push(result);
                    } else {
                        // Failed to execute task at framework level
                        return Some(MissionEvent::MissionStatusChanged {
                            mission_id: mission_id.clone(),
                            old_status: MissionStatus::GraphBuilt,
                            new_status: MissionStatus::ExecutionFailed,
                        });
                    }
                } else if task.task_type != "VerificationWorker" {
                    // Only error if it's not the Verification stub from earlier
                    return Some(MissionEvent::MissionStatusChanged {
                        mission_id: mission_id.clone(),
                        old_status: MissionStatus::GraphBuilt,
                        new_status: MissionStatus::ExecutionFailed,
                    });
                }
            }

            self.results
                .lock()
                .unwrap()
                .insert(mission_id.clone(), mission_results);

            return Some(MissionEvent::MissionStatusChanged {
                mission_id: mission_id.clone(),
                old_status: MissionStatus::GraphBuilt,
                new_status: MissionStatus::ExecutionCompleted, // Or transition to Verifying
            });
        }
        None
    }
}
