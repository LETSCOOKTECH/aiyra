use crate::kernel::deterministic::global_seed;
use chrono::{DateTime, TimeZone, Utc};
use std::time::SystemTime;

/// ClockRuntime provides deterministic time bridging between the Logical Counter
/// and Physical Time. By replacing `chrono::Utc::now()` with `ClockRuntime::now()`,
/// we guarantee that time progresses identically during Golden Replays.
pub struct ClockRuntime;

impl ClockRuntime {
    /// Get the deterministic current time as a Chrono DateTime
    pub fn now() -> DateTime<Utc> {
        let sys_time = global_seed().now();
        let dur = sys_time.duration_since(SystemTime::UNIX_EPOCH).unwrap();
        Utc.timestamp_opt(dur.as_secs() as i64, dur.subsec_nanos())
            .unwrap()
    }
}
