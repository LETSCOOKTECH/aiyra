use crate::kernel::envelope::UniversalEnvelope;
use crate::kernel::service_bus::SharedServiceBus;
use crate::kernel::universal::RuntimeError;
use serde::{de::DeserializeOwned, Serialize};
use std::collections::VecDeque;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct Journal {
    entries: RwLock<VecDeque<UniversalEnvelope>>,
    max_size: usize,
}

impl Journal {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: RwLock::new(VecDeque::with_capacity(max_size)),
            max_size,
        }
    }

    pub async fn append(&self, env: UniversalEnvelope) {
        let mut entries = self.entries.write().await;
        if entries.len() == self.max_size && self.max_size > 0 {
            entries.pop_front();
        }
        entries.push_back(env);
    }

    pub async fn replay(&self) -> Vec<UniversalEnvelope> {
        let entries = self.entries.read().await;
        entries.iter().cloned().collect()
    }
}

pub struct TypedRouter {
    bus: SharedServiceBus,
    journal: Journal,
}

impl TypedRouter {
    pub fn new(bus: SharedServiceBus, journal_size: usize) -> Arc<Self> {
        Arc::new(Self {
            bus,
            journal: Journal::new(journal_size),
        })
    }

    pub async fn publish_event<T: Serialize>(
        &self,
        topic: &str,
        source: &str,
        event: &T,
    ) -> Result<(), RuntimeError> {
        let env = UniversalEnvelope::event(source, topic)
            .payload_json(event)
            .build();

        self.journal.append(env.clone()).await;
        self.bus.publish(topic, env).await
    }

    pub async fn publish_command<T: Serialize>(
        &self,
        topic: &str,
        source: &str,
        target: &str,
        command: &T,
    ) -> Result<(), RuntimeError> {
        let env = UniversalEnvelope::command(source, target)
            .payload_json(command)
            .build();

        self.journal.append(env.clone()).await;
        self.bus.publish(topic, env).await
    }

    pub async fn subscribe<T: DeserializeOwned + Send + 'static>(
        &self,
        topic: &str,
    ) -> Result<tokio::sync::mpsc::Receiver<(T, UniversalEnvelope)>, RuntimeError> {
        let mut rx = self.bus.subscribe(topic).await?;
        let (tx, trx) = tokio::sync::mpsc::channel(1024);

        tokio::spawn(async move {
            while let Ok(env) = rx.recv().await {
                if let Ok(typed_event) = serde_json::from_slice::<T>(&env.payload) {
                    if tx.send((typed_event, env)).await.is_err() {
                        break;
                    }
                }
            }
        });

        Ok(trx)
    }

    pub async fn replay_topic(&self, topic: &str) -> Vec<UniversalEnvelope> {
        let entries = self.journal.replay().await;
        entries.into_iter().filter(|e| e.target == topic).collect()
    }

    pub fn inner_bus(&self) -> SharedServiceBus {
        self.bus.clone()
    }
}
