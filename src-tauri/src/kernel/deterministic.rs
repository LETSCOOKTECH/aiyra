use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

/// ExecutionSeed guarantees that all random numbers, UUIDs, and timestamps
/// generated during a runtime execution are 100% deterministic based on a
/// starting seed. This is mandatory for Golden Replay Certification.
pub struct ExecutionSeed {
    _seed_bytes: [u8; 32],
    rng: Mutex<StdRng>,
    logical_clock: Mutex<u64>,
    id_counter: Mutex<u64>,
}

pub static RUNTIME_SEED: OnceLock<ExecutionSeed> = OnceLock::new();

pub fn global_seed() -> &'static ExecutionSeed {
    RUNTIME_SEED.get_or_init(|| {
        ExecutionSeed::new([0u8; 32]) // Default seed for now
    })
}

impl ExecutionSeed {
    /// Create a new deterministic context from a 32-byte seed
    pub fn new(seed: [u8; 32]) -> Self {
        Self {
            _seed_bytes: seed,
            rng: Mutex::new(StdRng::from_seed(seed)),
            logical_clock: Mutex::new(0),
            id_counter: Mutex::new(0),
        }
    }

    /// Generate a deterministic UniversalID string (e.g., "MISSION-2026-0000001")
    pub fn generate_id(&self, prefix: &str) -> String {
        let mut counter = self.id_counter.lock().unwrap();
        *counter += 1;
        format!("{}-2026-{:07}", prefix, *counter)
    }

    /// Get a deterministic timestamp, advancing the logical clock by 1 millisecond
    pub fn now(&self) -> SystemTime {
        let mut clock = self.logical_clock.lock().unwrap();
        *clock += 1;

        // Epoch base: Jan 1, 2026, 00:00:00 UTC (arbitrary start for deterministic runs)
        let epoch = SystemTime::UNIX_EPOCH + Duration::from_secs(1767225600);
        epoch + Duration::from_millis(*clock)
    }

    /// Generate a deterministic random `u64`
    pub fn next_u64(&self) -> u64 {
        let mut rng = self.rng.lock().unwrap();
        let mut bytes = [0u8; 8];
        (*rng).fill_bytes(&mut bytes);
        u64::from_le_bytes(bytes)
    }
}
