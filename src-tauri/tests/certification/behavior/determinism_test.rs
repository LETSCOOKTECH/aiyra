use aiyra_core_lib::kernel::container::ServiceContainer;
use aiyra_core_lib::kernel::contract::RuntimeContract;
use aiyra_core_lib::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use aiyra_core_lib::kernel::PlatformKernel;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::time::Duration;

#[derive(Clone)]
struct MissionLog {
    entries: Arc<Mutex<Vec<String>>>,
}

impl MissionLog {
    fn new() -> Self {
        Self {
            entries: Arc::new(Mutex::new(Vec::new())),
        }
    }
    fn append(&self, entry: &str) {
        self.entries.lock().unwrap().push(entry.to_string());
    }
    fn hash_state(&self) -> String {
        let entries = self.entries.lock().unwrap();
        // Just join them. This is an exact state artifact.
        entries.join("\n")
    }
}

struct DeterminismMockRuntime {
    id: RuntimeId,
    contract: RuntimeContract,
    log: MissionLog,
}

impl DeterminismMockRuntime {
    fn new(id: &'static str, log: MissionLog) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(id)),
            contract: RuntimeContract::empty(id),
            log,
        }
    }
}

#[async_trait]
impl UniversalRuntime for DeterminismMockRuntime {
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }
    fn contract(&self) -> RuntimeContract {
        self.contract.clone()
    }
    fn dependencies(&self) -> &'static [RuntimeId] {
        &[]
    }
    async fn initialize(&mut self, _container: &ServiceContainer) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: initialize", self.id.0));
        Ok(())
    }
    async fn validate(&self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: validate", self.id.0));
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: self_test", self.id.0));
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: start", self.id.0));
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: pause", self.id.0));
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: resume", self.id.0));
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: stop", self.id.0));
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: shutdown", self.id.0));
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        self.log.append(&format!("{}: recover", self.id.0));
        Ok(())
    }
    async fn health_check(&self) -> RuntimeHealth {
        self.log.append(&format!("{}: health_check", self.id.0));
        RuntimeHealth::Healthy(HashMap::new())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

async fn run_mission_sequence(id: &str) -> String {
    let log = MissionLog::new();
    let mut kernel = PlatformKernel::new();

    // We register one runtime to avoid concurrency log interleaving which
    // would artificially fail determinism checks if the runtime executor
    // spawns initialization in tasks.
    let runtime1 = DeterminismMockRuntime::new("deterministic_target", log.clone());
    kernel.register_runtime(Box::new(runtime1));

    log.append(&format!("mission_start: {}", id));

    // Boot up the platform
    kernel
        .bootstrap(Duration::from_secs(5))
        .await
        .expect("Kernel bootstrap failed");

    // Perform operations
    // Note: removed health_check as it's not present on PlatformKernel directly
    // Instead just wait a tiny bit to ensure any async spawned tasks finish logging.
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Shutdown the platform
    kernel
        .shutdown(Duration::from_secs(5))
        .await
        .expect("Kernel shutdown failed");

    log.append(&format!("mission_end: {}", id));

    log.hash_state()
}

#[tokio::test]
async fn test_mission_determinism() {
    let iterations = 100;
    let mut expected_state = None;

    for i in 0..iterations {
        // We use the same ID string to ensure exact identical artifacts across iterations.
        // If we used `i` inside the ID, the string output would differ by iteration!
        let mission_id = "test-mission-001";

        let state_artifact = run_mission_sequence(mission_id).await;

        if let Some(expected) = &expected_state {
            assert_eq!(
                &state_artifact, expected,
                "Determinism failure on iteration {}! Output differs.",
                i
            );
        } else {
            expected_state = Some(state_artifact);
        }
    }
}
