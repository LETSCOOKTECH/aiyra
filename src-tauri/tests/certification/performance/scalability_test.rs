use async_trait::async_trait;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[tokio::test]
async fn test_concurrent_workflows_scalability() {
    use aiyra_core_lib::runtime::scheduler::SchedulerService;
    use aiyra_core_lib::runtime::storage::{SchedulerStorageImpl, StorageService};

    let service = StorageService::new_test().await;
    let storage = Arc::new(SchedulerStorageImpl { storage: service });

    let scheduler = Arc::new(SchedulerService::new(storage));

    let mut handles = Vec::new();
    let start = Instant::now();
    for i in 0..10_000 {
        let sched = scheduler.clone();
        handles.push(tokio::spawn(async move {
            sched
                .schedule_job(&format!("wf-{}", i), "0/1 * * * *", b"payload")
                .await
                .unwrap();
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    let jobs = scheduler.list_jobs().await.unwrap();
    assert_eq!(jobs.len(), 10_000);

    let elapsed = start.elapsed();
    println!("10,000 concurrent workflows took {:?}", elapsed);
}

#[tokio::test]
async fn test_journal_entries_scalability() {
    use aiyra_core_lib::runtime::journal::engine::JournalRuntime;
    use aiyra_core_lib::runtime::object::UniversalID;

    let journal = Arc::new(JournalRuntime::new());
    let mut handles = Vec::new();
    let start = Instant::now();

    // We process 100,000 journal entries.
    for i in 0..100 {
        let j = journal.clone();
        handles.push(tokio::spawn(async move {
            for k in 0..1000 {
                j.append_event(
                    format!("hash-{}-{}", i, k),
                    "seed".to_string(),
                    format!("corr-{}-{}", i, k),
                    "cause".to_string(),
                    "TEST_EVENT".to_string(),
                    UniversalID("ws-1".to_string()),
                    UniversalID("mission-1".to_string()),
                )
                .unwrap();
            }
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    let elapsed = start.elapsed();
    println!("100,000 journal entries took {:?}", elapsed);
}

#[tokio::test]
async fn test_sqlite_mock_graph_nodes_scalability() {
    use sqlx::sqlite::SqlitePoolOptions;

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect("sqlite::memory:")
        .await
        .unwrap();

    sqlx::query("CREATE TABLE mock_nodes (id TEXT PRIMARY KEY, data TEXT)")
        .execute(&pool)
        .await
        .unwrap();

    let start = Instant::now();

    for i in 0..100 {
        let mut tx = pool.begin().await.unwrap();
        for k in 0..10_000 {
            sqlx::query("INSERT INTO mock_nodes (id, data) VALUES (?, ?)")
                .bind(format!("node-{}-{}", i, k))
                .bind("mock-data")
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        tx.commit().await.unwrap();
    }

    let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM mock_nodes")
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(count.0, 1_000_000);
    let elapsed = start.elapsed();
    println!("1,000,000 mock graph nodes took {:?}", elapsed);
}
