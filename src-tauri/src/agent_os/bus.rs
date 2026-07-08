use std::collections::HashMap;
use tokio::sync::mpsc;
use crate::agent_os::messages::AgentMessage;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Actor-style Agent Bus for asynchronous inter-agent communication.
pub struct AgentBus {
    mailboxes: Arc<RwLock<HashMap<String, mpsc::Sender<AgentMessage>>>>,
}

impl AgentBus {
    pub fn new() -> Self {
        Self {
            mailboxes: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn register(&self, agent_id: String) -> mpsc::Receiver<AgentMessage> {
        let (tx, rx) = mpsc::channel(1024);
        let mut map = self.mailboxes.write().await;
        map.insert(agent_id, tx);
        rx
    }

    pub async fn send(&self, msg: AgentMessage) -> Result<(), String> {
        let map = self.mailboxes.read().await;
        if let Some(tx) = map.get(&msg.receiver) {
            tx.send(msg).await.map_err(|e| e.to_string())
        } else {
            Err(format!("Agent {} not found on bus", msg.receiver))
        }
    }

    pub async fn broadcast(&self, msg: AgentMessage) -> Result<(), String> {
        let map = self.mailboxes.read().await;
        for tx in map.values() {
            let _ = tx.send(msg.clone()).await;
        }
        Ok(())
    }
}
