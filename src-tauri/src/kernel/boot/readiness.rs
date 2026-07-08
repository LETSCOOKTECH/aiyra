use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ReadinessState {
    Created = 0,
    Loaded = 1,
    Configured = 2,
    Validated = 3,
    Initialized = 4,
    Started = 5,
    Healthy = 6,
    Available = 7,
    Connected = 8,
    Ready = 9,
    Certified = 10,
}

#[derive(Debug, Clone)]
pub struct ReadinessGates {
    pub current_state: ReadinessState,
}

impl Default for ReadinessGates {
    fn default() -> Self {
        Self::new()
    }
}

impl ReadinessGates {
    pub fn new() -> Self {
        Self {
            current_state: ReadinessState::Created,
        }
    }

    pub fn transition_to(
        &mut self,
        target: ReadinessState,
    ) -> Result<(), crate::kernel::KernelError> {
        let current = self.current_state as u8;
        let next = target as u8;

        if next == current + 1 || (current == 0 && next == 0) {
            self.current_state = target;
            Ok(())
        } else {
            Err(crate::kernel::KernelError::SystemError(format!(
                "Invalid readiness transition: {:?} -> {:?}",
                self.current_state, target
            )))
        }
    }

    pub fn is_ready(&self) -> bool {
        self.current_state >= ReadinessState::Ready
    }

    pub fn is_certified(&self) -> bool {
        self.current_state == ReadinessState::Certified
    }
}
