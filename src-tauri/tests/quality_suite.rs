#[path = "../quality/mod.rs"]
pub mod quality;

#[tokio::test]
async fn run_qualification_runtime() {
    let workspace_root = std::env::current_dir().unwrap();
    let result = quality::release::release_gate::evaluate_release(workspace_root).await;

    assert!(
        result.is_ok(),
        "The Boot System failed the Qualification Gate."
    );
}
