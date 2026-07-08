#[cfg(test)]
mod registry_tests {
    use crate::kernel::registry::errors::RegistryError;
    use crate::kernel::registry::events::{RegistryEvent, RegistryEventPublisher};
    use crate::kernel::registry::journal::{RegistryJournal, RegistryJournalEntry};
    use crate::kernel::registry::queries::RuntimeFilter;
    use crate::kernel::registry::registry::ConcurrentRuntimeRegistry;
    use crate::kernel::registry::state::RuntimeStatus;
    use crate::kernel::registry::types::{RegistryConfig, RuntimeInfo};
    use crate::kernel::registry::{HeartbeatMonitor, RuntimeRegistry, StaleEvictor};
    use crate::kernel::universal::RuntimeId;
    use async_trait::async_trait;
    use proptest::prelude::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::Duration;
    use tokio::sync::Mutex;
    use tokio::time::sleep;

    #[derive(Default, Clone)]
    struct MockPublisher {
        events: Arc<Mutex<Vec<RegistryEvent>>>,
    }

    #[async_trait]
    impl RegistryEventPublisher for MockPublisher {
        async fn publish(&self, event: RegistryEvent) -> Result<(), RegistryError> {
            self.events.lock().await.push(event);
            Ok(())
        }
    }

    #[derive(Default, Clone)]
    struct MockJournal {
        entries: Arc<Mutex<Vec<RegistryJournalEntry>>>,
    }

    #[async_trait]
    impl RegistryJournal for MockJournal {
        async fn append(&self, entry: RegistryJournalEntry) -> Result<(), RegistryError> {
            self.entries.lock().await.push(entry);
            Ok(())
        }
    }

    fn r_id(s: &str) -> RuntimeId {
        RuntimeId(std::borrow::Cow::Owned(s.to_string()))
    }

    fn r_info(s: &str) -> RuntimeInfo {
        RuntimeInfo { id: r_id(s) }
    }

    // 1. Unit Tests
    #[tokio::test]
    async fn test_basic_crud() {
        let registry = ConcurrentRuntimeRegistry::new(RegistryConfig::default(), None, None);
        let info = r_info("test.runtime");

        // Register
        assert!(registry.register(info.clone()).await.is_ok());

        // Get
        let fetched = registry.get(r_id("test.runtime")).await.unwrap();
        assert_eq!(fetched, Some(info.clone()));

        // List
        let list = registry.list(RuntimeFilter { status: None }).await.unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], info);

        // Deregister
        assert!(registry.deregister(r_id("test.runtime")).await.is_ok());

        // Get after deregister
        let fetched_after = registry.get(r_id("test.runtime")).await.unwrap();
        assert!(fetched_after.is_none());

        // Deregister unknown
        let result = registry.deregister(r_id("unknown")).await;
        assert!(matches!(result, Err(RegistryError::NotFound(_))));
    }

    #[tokio::test]
    async fn test_capacity_limits() {
        let config = RegistryConfig {
            max_active_runtimes: 2,
            ..Default::default()
        };
        let registry = ConcurrentRuntimeRegistry::new(config, None, None);

        assert!(registry.register(r_info("rt1")).await.is_ok());
        assert!(registry.register(r_info("rt2")).await.is_ok());

        let result = registry.register(r_info("rt3")).await;
        assert!(matches!(result, Err(RegistryError::CapacityExceeded)));
    }

    // 2. Integration Tests
    #[tokio::test]
    async fn test_integration_events_and_journal() {
        let publisher = Arc::new(MockPublisher::default());
        let journal = Arc::new(MockJournal::default());

        let config = RegistryConfig {
            heartbeat_timeout_ms: 100,
            ..Default::default()
        };

        let registry =
            ConcurrentRuntimeRegistry::new(config, Some(publisher.clone()), Some(journal.clone()));

        let info = r_info("integ.rt");

        // Register should fire events and append journal
        assert!(registry.register(info.clone()).await.is_ok());

        {
            let events = publisher.events.lock().await;
            assert_eq!(events.len(), 1);
            assert!(matches!(events[0], RegistryEvent::RuntimeRegistered(_)));
        }
        {
            let entries = journal.entries.lock().await;
            assert_eq!(entries.len(), 1);
            assert!(matches!(entries[0], RegistryJournalEntry::Registered(_)));
        }

        // Test Eviction integration
        sleep(Duration::from_millis(150)).await;
        assert!(registry.evict_stale().await.is_ok());

        {
            let events = publisher.events.lock().await;
            assert_eq!(events.len(), 3);
            // 0: Registered, 1: StatusChanged (to Stale), 2: Evicted
            assert!(matches!(
                events[1],
                RegistryEvent::RuntimeStatusChanged {
                    new_status: RuntimeStatus::Stale,
                    ..
                }
            ));
            assert!(matches!(events[2], RegistryEvent::RuntimeEvicted(_)));
        }

        {
            let entries = journal.entries.lock().await;
            assert_eq!(entries.len(), 2);
            assert!(matches!(entries[1], RegistryJournalEntry::Evicted(_)));
        }
    }

    // 3. Concurrency Tests
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn test_concurrency() {
        let registry = Arc::new(ConcurrentRuntimeRegistry::new(
            RegistryConfig::default(),
            None,
            None,
        ));
        let mut handles = vec![];

        let success_count = Arc::new(AtomicUsize::new(0));

        for i in 0..100 {
            let reg = registry.clone();
            let succ = success_count.clone();
            handles.push(tokio::spawn(async move {
                let info = r_info(&format!("rt.concurrent.{}", i));

                if reg.register(info.clone()).await.is_ok() {
                    succ.fetch_add(1, Ordering::SeqCst);
                }

                // Heartbeat a few times
                for _ in 0..5 {
                    let _ = reg.update_heartbeat(info.id.clone()).await;
                    tokio::task::yield_now().await;
                }

                let _ = reg.deregister(info.id).await;
            }));
        }

        for h in handles {
            let _ = h.await;
        }

        let snap = registry.snapshot().await.unwrap();
        assert_eq!(snap.entries.len(), 0);
        assert_eq!(success_count.load(Ordering::SeqCst), 100);
        assert_eq!(
            registry
                .metrics()
                .total_registrations
                .load(Ordering::SeqCst),
            100
        );
        assert_eq!(
            registry
                .metrics()
                .total_deregistrations
                .load(Ordering::SeqCst),
            100
        );
    }

    // 4. Property Tests
    proptest! {
        #![proptest_config(ProptestConfig::with_cases(100))]
        #[test]
        fn test_registry_property(id_num in 0..1000u32, actions in prop::collection::vec(0..3u8, 1..20)) {
            let rt = tokio::runtime::Runtime::new().unwrap();
            rt.block_on(async {
                let registry = ConcurrentRuntimeRegistry::new(
                    RegistryConfig { max_active_runtimes: 1000, ..Default::default() },
                    None, None
                );

                let id_str = format!("rt.prop.{}", id_num);
                let info = r_info(&id_str);

                for action in actions {
                    match action {
                        0 => {
                            let _ = registry.register(info.clone()).await;
                        },
                        1 => {
                            let _ = registry.update_heartbeat(info.id.clone()).await;
                        },
                        2 => {
                            let _ = registry.deregister(info.id.clone()).await;
                        },
                        _ => unreachable!(),
                    }
                }
            });
        }
    }
}
