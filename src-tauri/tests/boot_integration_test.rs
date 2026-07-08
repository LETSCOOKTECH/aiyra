use aiyra_core_lib::kernel::PlatformKernel;
use std::time::Duration;

#[tokio::test]
async fn test_full_boot_integration() {
    let mut kernel = PlatformKernel::new();
    let result = kernel.bootstrap(Duration::from_millis(500)).await;
    assert!(result.is_ok(), "Boot sequence failed: {:?}", result.err());
}
