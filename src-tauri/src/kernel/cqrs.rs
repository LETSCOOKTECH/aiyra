use async_trait::async_trait;
use std::fmt::Debug;

pub trait Command: Send + Sync + Debug + Clone {}
pub trait Event: Send + Sync + Debug + Clone {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CqrsError {
    InvalidCommand(String),
    IllegalStateTransition(String),
    ExecutionFailed(String),
}

/// An Aggregate Root that handles commands, produces events, and applies events to its state.
#[async_trait]
pub trait Aggregate: Default + Send + Sync {
    type Command: Command;
    type Event: Event;

    /// Validates and executes a command, returning a list of events or an error.
    /// This method MUST NOT mutate state directly.
    async fn handle(&self, command: Self::Command) -> Result<Vec<Self::Event>, CqrsError>;

    /// Mutates the state of the aggregate based on an event.
    /// This method MUST be deterministic and infallible (or panic on corrupted events).
    fn apply(&mut self, event: &Self::Event);

    /// Rehydrates the aggregate from a history of events.
    fn rehydrate(events: &[Self::Event]) -> Self {
        let mut aggregate = Self::default();
        for event in events {
            aggregate.apply(event);
        }
        aggregate
    }
}
