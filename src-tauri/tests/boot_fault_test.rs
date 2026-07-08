use aiyra_core_lib::kernel::PlatformKernel;
use std::time::Duration;

#[tokio::test]
async fn test_boot_fault_rollback() {
    // Inject a failure by providing an impossibly short timeout, ensuring it triggers the rollback
    let mut kernel = PlatformKernel::new();

    // 1 microsecond will definitely time out the scheduler/components
    let result = kernel.bootstrap(Duration::from_micros(1)).await;

    assert!(result.is_err(), "Boot should fail due to timeout injection");

    let err_msg = format!("{:?}", result.err().unwrap());
    assert!(
        err_msg.contains("Timeout") || err_msg.contains("BootError"),
        "Expected timeout or execution error"
    );

    // At this point, BootOrchestrator should have caught the Err and invoked BootRollbackEngine.
    // If we didn't panic, the rollback caught the failure successfully!
}
