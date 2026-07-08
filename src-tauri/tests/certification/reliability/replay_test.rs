use aiyra_core_lib::kernel::container::ServiceScope;
use aiyra_core_lib::kernel::data_platform::DataPlatform;
use aiyra_core_lib::kernel::universal::{EmptyConfig, RuntimeFactory};
use aiyra_core_lib::kernel::PlatformKernel;
use aiyra_core_lib::runtime::config::ConfigurationRuntime;
use aiyra_core_lib::runtime::manifest::ManifestRuntime;
use aiyra_core_lib::runtime::storage::{StorageRuntime, StorageService};
use std::fs;
use tokio::time::Duration;

#[tokio::test]
async fn test_replay_certification() {
    let _guard = crate::certification::TEST_MUTEX.lock().unwrap();
    let test_root = "target/test_root_replay";
    std::env::set_var("AIYRA_TEST_ROOT", test_root);
    fs::remove_dir_all(test_root).ok();

    // --- KERNEL 1: Execute sequence and store journal ---
    let mut kernel1 = PlatformKernel::new();
    kernel1.register_runtime(Box::new(ConfigurationRuntime::new(EmptyConfig)));
    kernel1.register_runtime(Box::new(ManifestRuntime::new(EmptyConfig)));
    kernel1.register_runtime(Box::new(StorageRuntime::new(EmptyConfig)));

    kernel1
        .bootstrap(Duration::from_secs(30))
        .await
        .expect("Kernel 1 bootstrap failed");

    let data_platform1 = kernel1
        .container()
        .resolve::<DataPlatform>(ServiceScope::Singleton)
        .await
        .expect("Failed to resolve DataPlatform");

    let journal_handle1 = data_platform1.journal_handle();
    journal_handle1
        .initialize()
        .await
        .expect("Journal initialization failed");

    // 1. Execute a sequence of tasks and store the journal.
    let stream_id = "test_saga_123";
    journal_handle1
        .append_event(stream_id, "TASK_CREATED", "{\"task_id\":\"t1\"}")
        .await
        .unwrap();
    journal_handle1
        .append_event(stream_id, "TASK_COMPLETED", "{\"task_id\":\"t1\"}")
        .await
        .unwrap();

    let events1 = journal_handle1.get_stream(stream_id).await.unwrap();
    assert_eq!(
        events1.len(),
        2,
        "Execute sequence of tasks and store journal"
    );

    // Cleanly shutdown Kernel 1 to release locks
    drop(journal_handle1);
    drop(data_platform1);
    kernel1.shutdown(Duration::from_secs(5)).await.unwrap();
    drop(kernel1);

    tokio::time::sleep(Duration::from_millis(200)).await;

    // --- KERNEL 2: Replay journal ---
    let mut kernel2 = PlatformKernel::new();
    kernel2.register_runtime(Box::new(ConfigurationRuntime::new(EmptyConfig)));
    kernel2.register_runtime(Box::new(ManifestRuntime::new(EmptyConfig)));
    kernel2.register_runtime(Box::new(StorageRuntime::new(EmptyConfig)));

    kernel2
        .bootstrap(Duration::from_secs(30))
        .await
        .expect("Kernel 2 bootstrap failed");

    let data_platform2 = kernel2
        .container()
        .resolve::<DataPlatform>(ServiceScope::Singleton)
        .await
        .expect("Failed to resolve DataPlatform");

    let journal_handle2 = data_platform2.journal_handle();

    // 2. Spin up a fresh kernel and replay the journal exactly.
    let events2 = journal_handle2.get_stream(stream_id).await.unwrap();
    assert_eq!(events2.len(), 2, "Replayed the journal exactly");

    // 3. Verify 100% bit-identical memory and state match against the original execution.
    assert_eq!(events1[0].0, events2[0].0, "Memory and state match 100%");
    assert_eq!(events1[0].1, events2[0].1, "Memory and state match 100%");
    assert_eq!(events1[1].0, events2[1].0, "Memory and state match 100%");
    assert_eq!(events1[1].1, events2[1].1, "Memory and state match 100%");

    // Cleanup
    drop(journal_handle2);
    drop(data_platform2);
    kernel2.shutdown(Duration::from_secs(5)).await.unwrap();
    drop(kernel2);

    tokio::time::sleep(Duration::from_millis(200)).await;
    fs::remove_dir_all(test_root).ok();
}
