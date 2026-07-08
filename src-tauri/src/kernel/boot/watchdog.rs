use crate::kernel::KernelResult;
use tokio::time::{Duration, Instant};

pub struct BootWatchdog {
    max_stall_duration: Duration,
    last_heartbeat: Instant,
}

impl BootWatchdog {
    pub fn new() -> Self {
        Self {
            max_stall_duration: Duration::from_secs(5),
            last_heartbeat: Instant::now(),
        }
    }

    pub fn heartbeat(&mut self) {
        self.last_heartbeat = Instant::now();
    }

    pub fn check_stall(&self) -> KernelResult<()> {
        if self.last_heartbeat.elapsed() > self.max_stall_duration {
            return Err(crate::kernel::KernelError::Timeout(
                "Watchdog stall detected".into(),
            ));
        }
        Ok(())
    }
}
