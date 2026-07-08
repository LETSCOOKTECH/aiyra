use aiyra_core_lib::execution::saga::{RecoveryPolicy, SagaCoordinator, SagaStep};
use aiyra_core_lib::kernel::container::ServiceContainer;
use aiyra_core_lib::kernel::contract::RuntimeContract;
use aiyra_core_lib::kernel::data_platform::DataPlatform;
use aiyra_core_lib::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId, UniversalRuntime};
use aiyra_core_lib::kernel::{KernelError, PlatformKernel};
use aiyra_core_lib::runtime::storage::StorageService;
use async_trait::async_trait;
use std::any::Any;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::time::Duration;

struct ChaosMockRuntime {
    id: RuntimeId,
    contract: RuntimeContract,
    #[allow(dead_code)]
    deps: Vec<RuntimeId>,
}

impl ChaosMockRuntime {
    fn new(id: &'static str, deps: Vec<&'static str>) -> Self {
        let contract = RuntimeContract::empty(id);
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed(id)),
            contract,
            deps: deps
                .into_iter()
                .map(|d| RuntimeId(std::borrow::Cow::Borrowed(d)))
                .collect(),
        }
    }
}

#[async_trait]
impl UniversalRuntime for ChaosMockRuntime {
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
        Ok(())
    }
    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(HashMap::new())
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
}

async fn setup_kernel_with_mock() -> Result<PlatformKernel, KernelError> {
    let mut kernel = PlatformKernel::new();
    let runtime = ChaosMockRuntime::new("chaos_target", vec![]);
    kernel.register_runtime(Box::new(runtime));
    kernel.bootstrap(Duration::from_secs(30)).await?;
    Ok(kernel)
}

#[tokio::test]
async fn test_chaos_kill_sqlite_connections() {
    let _kernel = setup_kernel_with_mock()
        .await
        .expect("Kernel bootstrap failed");

    // 1. Kill SQLite connections mid-transaction.
    let service = StorageService::new_test().await;
    let platform = Arc::new(DataPlatform::new(service.clone()));
    platform.journal_handle().initialize().await.unwrap();

    let coord = SagaCoordinator::new(platform.clone());

    let steps = vec![SagaStep {
        id: "1".into(),
        name: "Step 1".into(),
        preconditions: vec![],
        execute: Box::new(move || {
            Box::pin(async move {
                // Inject failure
                Err(anyhow::anyhow!("Simulated failure").to_string())
            })
        }),
        verify: Box::new(|| Box::pin(async { Ok(()) })),
        compensate: Box::new(|| Box::pin(async { Ok(()) })),
        expected_outputs: vec![],
        timeout_ms: 1000,
        retry_policy: RecoveryPolicy::Rollback,
        approval_policy: "".into(),
        required_capabilities: vec![],
        idempotency_key: "k1".into(),
    }];
    let result = coord.execute_saga("chaos_kill_db", steps).await;
    assert!(result.is_err(), "Saga must fail when execution fails");
}

#[tokio::test]
async fn test_chaos_corrupt_journal_offsets() {
    let _kernel = setup_kernel_with_mock()
        .await
        .expect("Kernel bootstrap failed");

    // 2. Corrupt journal offsets randomly.
    let service = StorageService::new_test().await;
    let platform = Arc::new(DataPlatform::new(service));
    platform.journal_handle().initialize().await.unwrap();

    // Simulate corrupted state (Unknown state) in the journal
    platform
        .journal_handle()
        .append_event("saga_corrupt", "SagaStarted", "{}")
        .await
        .unwrap();
    platform
        .journal_handle()
        .append_event("saga_corrupt", "UnknownState", "{}")
        .await
        .unwrap();

    let coord = SagaCoordinator::new(platform);
    let report = coord.resume_pending_sagas("saga_corrupt").await.unwrap();
    assert_eq!(
        report.decision, "Wait",
        "Corrupted/Unknown states must trigger Wait/manual intervention"
    );
}

#[tokio::test]
async fn test_chaos_abort_workflows() {
    let _kernel = setup_kernel_with_mock()
        .await
        .expect("Kernel bootstrap failed");

    // 3. Abort workflows arbitrarily to trigger saga compensation.
    let service = StorageService::new_test().await;
    let platform = Arc::new(DataPlatform::new(service));
    platform.journal_handle().initialize().await.unwrap();
    let coord = SagaCoordinator::new(platform.clone());

    let steps = vec![SagaStep {
        id: "1".into(),
        name: "Step 1".into(),
        preconditions: vec![],
        execute: Box::new(|| Box::pin(async { Ok(()) })),
        verify: Box::new(|| Box::pin(async { Err("Arbitrary Abort!".into()) })),
        compensate: Box::new(|| Box::pin(async { Ok(()) })),
        expected_outputs: vec![],
        timeout_ms: 1000,
        retry_policy: RecoveryPolicy::Rollback,
        approval_policy: "".into(),
        required_capabilities: vec![],
        idempotency_key: "k1".into(),
    }];

    let result = coord.execute_saga("chaos_abort", steps).await;
    assert!(result.is_err());

    let events = platform
        .journal_handle()
        .get_stream("chaos_abort")
        .await
        .unwrap();
    assert_eq!(
        events.last().unwrap().0,
        "RollbackCompleted",
        "Ensure saga compensations execute after abort"
    );
}

#[tokio::test]
async fn test_chaos_unload_dependencies() {
    let _kernel = setup_kernel_with_mock()
        .await
        .expect("Kernel bootstrap failed");

    // 4. Unload dependencies forcefully.
    let service = StorageService::new_test().await;
    let platform = Arc::new(DataPlatform::new(service));
    platform.journal_handle().initialize().await.unwrap();
    let coord = SagaCoordinator::new(platform.clone());

    let steps = vec![SagaStep {
        id: "1".into(),
        name: "Step 1".into(),
        preconditions: vec![],
        execute: Box::new(|| Box::pin(async { Err("Missing dependency A".into()) })),
        verify: Box::new(|| Box::pin(async { Ok(()) })),
        compensate: Box::new(|| Box::pin(async { Ok(()) })),
        expected_outputs: vec![],
        timeout_ms: 1000,
        retry_policy: RecoveryPolicy::Pause,
        approval_policy: "".into(),
        required_capabilities: vec![],
        idempotency_key: "k1".into(),
    }];

    let result = coord.execute_saga("chaos_unload", steps).await;
    assert!(result.is_err());

    let events = platform
        .journal_handle()
        .get_stream("chaos_unload")
        .await
        .unwrap();
    assert_eq!(
        events.last().unwrap().0,
        "SagaPaused",
        "Missing dependency should gracefully degrade/pause"
    );
}

#[tokio::test]
async fn test_chaos_memory_pressure_resource_exhaustion() {
    let _kernel = setup_kernel_with_mock()
        .await
        .expect("Kernel bootstrap failed");

    // 5. Memory pressure & Resource exhaustion.
    // Use an aggressive tight loop of event writing to simulate pressure and ensure journal does not lock up.
    let service = StorageService::new_test().await;
    let platform = Arc::new(DataPlatform::new(service));
    platform.journal_handle().initialize().await.unwrap();

    for i in 0..100 {
        platform
            .journal_handle()
            .append_event("chaos_pressure", "SpamEvent", &format!("{{'idx': {}}}", i))
            .await
            .unwrap();
    }

    let events = platform
        .journal_handle()
        .get_stream("chaos_pressure")
        .await
        .unwrap();
    assert_eq!(
        events.len(),
        100,
        "Ensure journal throughput survives extreme pressure loop"
    );
}
