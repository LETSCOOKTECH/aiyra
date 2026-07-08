use aiyra_core_lib::kernel::container::{ServiceContainer, ServiceScope};
use aiyra_core_lib::kernel::data_platform::DataPlatform;
use aiyra_core_lib::kernel::universal::{EmptyConfig, RuntimeFactory, UniversalRuntime};
use aiyra_core_lib::runtime::config::ConfigurationRuntime;
use aiyra_core_lib::runtime::storage::{StorageRuntime, StorageService};
use std::fs;
use tokio::time::Duration;

#[tokio::test]
async fn test_data_platform_wal_and_concurrency() {
    let _guard = crate::certification::TEST_MUTEX.lock().unwrap();
    // 1. Redirect configuration and storage to a local test directory
    let test_root = "target/test_root_dp";
    std::env::set_var("AIYRA_TEST_ROOT", test_root);

    // Clean up any stale test database files
    fs::remove_dir_all(test_root).ok();

    let container = ServiceContainer::new();

    // 2. Initialize ConfigurationRuntime
    let mut config_runtime = ConfigurationRuntime::new(EmptyConfig);
    config_runtime.initialize(&container).await.unwrap();

    // 3. Initialize StorageRuntime
    let mut storage_runtime = StorageRuntime::new(EmptyConfig);
    storage_runtime.initialize(&container).await.unwrap();

    // 4. Resolve the StorageService and verify it has the correct pool settings
    let storage_service = container
        .resolve::<StorageService>(ServiceScope::Singleton)
        .await
        .unwrap();

    // 5. Verify journal mode is WAL
    let pool = storage_service.pool();
    let mode: String = sqlx::query_scalar("PRAGMA journal_mode;")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(mode.to_lowercase(), "wal");

    // 6. Verify synchronous is NORMAL
    let sync_mode: i64 = sqlx::query_scalar("PRAGMA synchronous;")
        .fetch_one(pool)
        .await
        .unwrap();
    assert!(
        sync_mode == 1 || sync_mode == 2,
        "Unexpected synchronous mode: {}",
        sync_mode
    ); // 1 = NORMAL, 2 = FULL

    // 7. Verify DataPlatform integrity check passes
    let data_platform = DataPlatform::new(storage_service.clone());
    let integrity_report = data_platform.integrity_check().await;
    assert!(
        integrity_report.passed,
        "Integrity check failed: {}",
        integrity_report.details
    );

    // 8. Test concurrent reads using StateDataHandle
    let state_handle = data_platform.state_handle();
    state_handle.initialize().await.unwrap();
    state_handle
        .store_object("test_id", "test_owner", "Task", "{}", 1)
        .await
        .unwrap();

    let mut handles = vec![];
    for i in 0..10 {
        let handle_clone = state_handle.clone();
        handles.push(tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(i * 5)).await;
            let loaded = handle_clone.retrieve_object("test_id").await.unwrap();
            assert!(loaded.is_some());
            let (data, version) = loaded.unwrap();
            assert_eq!(data, "{}");
            assert_eq!(version, 1);
        }));
    }

    for h in handles {
        h.await.unwrap();
    }

    // Clean up files after the pool is closed (by dropping service container and storage_service references)
    drop(storage_service);
    drop(container);

    // Allow pool some time to close connections on drop
    tokio::time::sleep(Duration::from_millis(200)).await;
    fs::remove_dir_all(test_root).ok();
}
