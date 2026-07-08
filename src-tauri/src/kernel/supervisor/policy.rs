use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartPolicy {
    OneForOne,
    RestForOne,
    AllForOne,
}

#[derive(Debug, Clone)]
pub struct SupervisorConfig {
    pub policy: RestartPolicy,
    pub max_restarts: usize,
    pub time_window: Duration,
}

impl Default for SupervisorConfig {
    fn default() -> Self {
        Self {
            policy: RestartPolicy::OneForOne,
            max_restarts: 3,
            time_window: Duration::from_secs(5),
        }
    }
}
