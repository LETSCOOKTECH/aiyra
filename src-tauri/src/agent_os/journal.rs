use std::sync::Arc;
use tokio::sync::RwLock;
use crate::agent_os::messages::AgentMessage;

/// Persists every inter-agent exchange for replay, learning, and debugging.
#[derive(Clone)]
pub struct ConversationJournal {
    messages: Arc<RwLock<Vec<AgentMessage>>>,
}

impl ConversationJournal {
    pub fn new() -> Self {
        Self {
            messages: Arc::new(RwLock::new(Vec::new())),
        }
    }

    pub async fn record(&self, msg: AgentMessage) {
        let mut guard = self.messages.write().await;
        guard.push(msg);
    }

    pub async fn replay(&self, mission_id: &str) -> Vec<AgentMessage> {
        let guard = self.messages.read().await;
        guard.iter()
            .filter(|m| m.mission_id == mission_id)
            .cloned()
            .collect()
    }
}
