use aiyra_core_lib::kernel::container::ServiceContainer;
use aiyra_core_lib::kernel::universal::{EmptyConfig, RuntimeFactory, UniversalRuntime};
use aiyra_core_lib::runtime::config::ConfigurationRuntime;
use aiyra_core_lib::runtime::storage::StorageRuntime;
use aiyra_core_lib::security::runtime::SecurityRuntime;
use aiyra_core_lib::security::vault::Secret;
use std::fs;
use tokio::time::Duration;

#[tokio::test]
async fn test_integrated_security_vault_flow() {
    let _guard = crate::certification::TEST_MUTEX.lock().unwrap();
    let test_root = "target/test_root_vault";
    std::env::set_var("AIYRA_TEST_ROOT", test_root);
    std::env::set_var("AIYRA_MASTER_KEY", "system_vault_test_password");

    // Clean up
    fs::remove_dir_all(test_root).ok();

    let container = ServiceContainer::new();

    // Initialize in dependencies order: Configuration -> Storage -> Security
    let mut config_runtime = ConfigurationRuntime::new(EmptyConfig);
    config_runtime.initialize(&container).await.unwrap();

    let mut storage_runtime = StorageRuntime::new(EmptyConfig);
    storage_runtime.initialize(&container).await.unwrap();

    let mut security_runtime = SecurityRuntime::new();
    security_runtime.validate().await.unwrap();
    security_runtime.initialize(&container).await.unwrap();

    // Resolve SecurityRuntime engine
    let engine = security_runtime.engine().unwrap();
    let vault = engine.vault();

    // Store a mock Anthropic API key
    vault
        .store(
            "anthropic_key",
            Secret("sk-ant-api03-123456789".to_string()),
        )
        .await
        .unwrap();

    // Check key listing
    let keys = vault.list_keys().await.unwrap();
    assert_eq!(keys, vec!["anthropic_key".to_string()]);

    // Retrieve and verify
    let key_retrieved = vault.retrieve("anthropic_key").await.unwrap().unwrap();
    assert_eq!(key_retrieved.0, "sk-ant-api03-123456789");

    // Check display formatting is redacted
    let debug_formatted = format!("{:?}", key_retrieved);
    assert_eq!(debug_formatted, "********");
    assert!(!debug_formatted.contains("sk-ant"));

    // Cleanup
    drop(container);
    tokio::time::sleep(Duration::from_millis(200)).await;
    fs::remove_dir_all(test_root).ok();

    std::env::remove_var("AIYRA_TEST_ROOT");
    std::env::remove_var("AIYRA_MASTER_KEY");
}
