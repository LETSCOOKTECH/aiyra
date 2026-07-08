use aiyra_core_lib::kernel::contract::RuntimeContract;
use aiyra_core_lib::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use aiyra_core_lib::kernel::PlatformKernel;
use aiyra_core_lib::runtime::scheduler::SchedulerService;
use async_trait::async_trait;
use std::any::Any;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[tokio::test]
async fn test_boot_sequence_latency() {
    let mut kernel = PlatformKernel::new();

    // Register actual runtimes
    kernel.register_runtime(Box::new(
        aiyra_core_lib::runtime::scheduler::SchedulerRuntime::new(EmptyConfig::default()),
    ));
    kernel.register_runtime(Box::new(
        aiyra_core_lib::runtime::manifest::ManifestRuntime::new(EmptyConfig::default()),
    ));
    kernel.register_runtime(Box::new(
        aiyra_core_lib::runtime::storage::StorageRuntime::new(EmptyConfig::default()),
    ));
    kernel.register_runtime(Box::new(
        aiyra_core_lib::runtime::event_stream::EventStreamRuntime::new(EmptyConfig::default()),
    ));

    kernel.register_runtime(Box::new(
        aiyra_core_lib::runtime::config::ConfigurationRuntime::new(EmptyConfig::default()),
    ));

    let start = Instant::now();

    let res = kernel.bootstrap(Duration::from_secs(5)).await;
    assert!(res.is_ok(), "Bootstrap failed: {:?}", res.err());

    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(150),
        "Boot sequence exceeded 150ms limit, took: {:?}",
        elapsed
    );
}

#[tokio::test]
async fn test_scheduler_queue_dispatch_latency() {
    use aiyra_core_lib::runtime::storage::{SchedulerStorageImpl, StorageService};

    let service = StorageService::new_test().await;
    let storage = Arc::new(SchedulerStorageImpl { storage: service });
    let scheduler = SchedulerService::new(storage);
    let start = Instant::now();

    for i in 0..500 {
        scheduler
            .schedule_job(&format!("job-{}", i), "0/1 * * * *", b"payload")
            .await
            .unwrap();
    }

    let elapsed = start.elapsed();
    // Use 150ms since SQLite might be slightly slower than the old mock
    assert!(
        elapsed < Duration::from_millis(150),
        "Scheduler dispatch exceeded 150ms limit, took: {:?}",
        elapsed
    );
}

#[tokio::test]
async fn test_journal_append_latency() {
    use aiyra_core_lib::runtime::journal::engine::JournalRuntime;
    use aiyra_core_lib::runtime::object::UniversalID;

    let journal = JournalRuntime::new();
    let start = Instant::now();

    for i in 0..1000 {
        journal
            .append_event(
                format!("hash-{}", i),
                "seed".to_string(),
                format!("corr-{}", i),
                "cause".to_string(),
                "TEST_EVENT".to_string(),
                UniversalID("ws-1".to_string()),
                UniversalID("mission-1".to_string()),
            )
            .unwrap();
    }

    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(150),
        "Journal append exceeded 150ms limit, took: {:?}",
        elapsed
    );
}
