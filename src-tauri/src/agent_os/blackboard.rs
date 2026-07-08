use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Shared state for missions.
/// Only the Coordinator writes. Other agents read.
#[derive(Clone, Debug)]
pub struct MissionBlackboard {
    state: Arc<RwLock<BlackboardState>>,
}

#[derive(Clone, Debug, Default)]
pub struct BlackboardState {
    pub active_mission: Option<String>,
    pub current_plan_json: String,
    pub shared_context: HashMap<String, String>,
    pub open_risks: Vec<String>,
    pub progress: u8,
}

impl MissionBlackboard {
    pub fn new() -> Self {
        Self {
            state: Arc::new(RwLock::new(BlackboardState::default())),
        }
    }

    pub async fn read(&self) -> BlackboardState {
        self.state.read().await.clone()
    }

    pub async fn update<F>(&self, modifier: F) 
    where F: FnOnce(&mut BlackboardState) {
        let mut guard = self.state.write().await;
        modifier(&mut *guard);
    }
}
