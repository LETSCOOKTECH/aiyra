use crate::execution::record::ExecutionRecord;
use crate::kernel::data_platform::DataPlatform;
use serde::{Deserialize, Serialize};
use std::pin::Pin;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecoveryPolicy {
    Retry,
    Rollback,
    Pause,
    AwaitApproval,
    AwaitDependency,
    Abort,
}

pub struct SagaStep {
    pub id: String,
    pub name: String,
    pub preconditions: Vec<String>,
    pub execute: Box<
        dyn Fn() -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + Sync>>
            + Send
            + Sync,
    >,
    pub verify: Box<
        dyn Fn() -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + Sync>>
            + Send
            + Sync,
    >,
    pub compensate: Box<
        dyn Fn() -> Pin<Box<dyn std::future::Future<Output = Result<(), String>> + Send + Sync>>
            + Send
            + Sync,
    >,
    pub expected_outputs: Vec<String>,
    pub timeout_ms: u64,
    pub retry_policy: RecoveryPolicy,
    pub approval_policy: String,
    pub required_capabilities: Vec<String>,
    pub idempotency_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SagaState {
    Created,
    Running,
    Paused,
    RollbackInProgress,
    RolledBack,
    Aborted,
    Completed,
}

pub struct SagaCoordinator {
    platform: Arc<DataPlatform>,
}

#[derive(Debug)]
pub struct RecoveryDecisionReport {
    pub saga_id: String,
    pub resumed: bool,
    pub decision: String,
    pub reason: String,
}

impl SagaCoordinator {
    pub fn new(platform: Arc<DataPlatform>) -> Self {
        Self { platform }
    }

    /// Primary execution flow of a Saga transaction
    pub async fn execute_saga(&self, saga_id: &str, steps: Vec<SagaStep>) -> Result<(), String> {
        let handle = self.platform.journal_handle();
        handle.append_event(saga_id, "SagaStarted", "{}").await?;

        let mut completed_steps = Vec::new();

        for step in steps {
            let mut record = ExecutionRecord {
                saga_id: saga_id.to_string(),
                step_id: step.id.clone(),
                runtime_id: step.name.clone(),
                ..Default::default()
            };

            // Execution Phase
            match (step.execute)().await {
                Ok(_) => {
                    // Verification Phase
                    match (step.verify)().await {
                        Ok(_) => {
                            record.verification = true;
                            record.end_time = Some(
                                crate::kernel::deterministic::global_seed()
                                    .now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_millis() as u64,
                            );

                            let payload =
                                serde_json::to_string(&record).unwrap_or_else(|_| "{}".to_string());
                            handle
                                .append_event(saga_id, "StepCompleted", &payload)
                                .await?;
                            completed_steps.push(step);
                        }
                        Err(err) => {
                            record.verification = false;
                            record.end_time = Some(
                                crate::kernel::deterministic::global_seed()
                                    .now()
                                    .duration_since(std::time::UNIX_EPOCH)
                                    .unwrap()
                                    .as_millis() as u64,
                            );
                            let payload =
                                serde_json::to_string(&record).unwrap_or_else(|_| err.clone());

                            handle
                                .append_event(saga_id, "VerificationFailed", &payload)
                                .await?;
                            self.handle_failure(saga_id, &step, completed_steps, &handle)
                                .await?;
                            return Err(format!("Step {} verification failed: {}", step.name, err));
                        }
                    }
                }
                Err(err) => {
                    record.end_time = Some(
                        crate::kernel::deterministic::global_seed()
                            .now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .unwrap()
                            .as_millis() as u64,
                    );
                    let payload = serde_json::to_string(&record).unwrap_or_else(|_| err.clone());
                    handle.append_event(saga_id, "StepFailed", &payload).await?;
                    self.handle_failure(saga_id, &step, completed_steps, &handle)
                        .await?;
                    return Err(format!("Step {} execution failed: {}", step.name, err));
                }
            }
        }

        handle.append_event(saga_id, "SagaCompleted", "{}").await?;
        Ok(())
    }

    async fn handle_failure(
        &self,
        saga_id: &str,
        failed_step: &SagaStep,
        mut completed_steps: Vec<SagaStep>,
        handle: &crate::kernel::data_platform::JournalDataHandle,
    ) -> Result<(), String> {
        match failed_step.retry_policy {
            RecoveryPolicy::Retry => {
                handle
                    .append_event(saga_id, "RetryScheduled", &failed_step.id)
                    .await?;
                // ExecutionCoordinator manages the retry loop; coordinator records policy.
            }
            RecoveryPolicy::Pause => {
                handle
                    .append_event(saga_id, "SagaPaused", &failed_step.id)
                    .await?;
            }
            RecoveryPolicy::Abort => {
                handle
                    .append_event(saga_id, "SagaAborted", &failed_step.id)
                    .await?;
            }
            RecoveryPolicy::Rollback => {
                handle
                    .append_event(saga_id, "RollbackStarted", &failed_step.id)
                    .await?;

                // Reverse order for compensation
                completed_steps.reverse();
                for step in completed_steps {
                    match (step.compensate)().await {
                        Ok(_) => {
                            handle
                                .append_event(saga_id, "CompensationCompleted", &step.id)
                                .await?;
                        }
                        Err(err) => {
                            handle
                                .append_event(saga_id, "CompensationFailed", &err)
                                .await?;
                            return Err(format!(
                                "Fatal: Compensation failed for {}: {}",
                                step.id, err
                            ));
                        }
                    }
                }
                handle
                    .append_event(saga_id, "RollbackCompleted", "{}")
                    .await?;
            }
            _ => {
                handle
                    .append_event(saga_id, "UnhandledPolicy", &failed_step.id)
                    .await?;
            }
        }
        Ok(())
    }

    /// Crash recovery flow reconstructs state and generates a decision report
    pub async fn resume_pending_sagas(
        &self,
        saga_id: &str,
    ) -> Result<RecoveryDecisionReport, String> {
        let handle = self.platform.journal_handle();

        // 1. Read Journal
        let events = handle.get_stream(saga_id).await?;
        if events.is_empty() {
            return Err("Saga not found".into());
        }

        // 2. Reconstruct State
        let last_event = events.last().unwrap().0.clone();

        // 3. Validate DataPlatform (ensure DB is available)
        if !self.platform.integrity_check().await.passed {
            return Err("DataPlatform validation failed".into());
        }

        // 4. Validate Runtimes & Resources (handled by ExecutionCoordinator in a full system)

        // 5. Decide
        let (resumed, decision, reason) = match last_event.as_str() {
            "SagaStarted" | "StepCompleted" => (true, "Continue", "Saga was in progress"),
            "RollbackStarted" | "CompensationCompleted" => {
                (true, "Rollback", "Saga was rolling back")
            }
            "SagaPaused" => (false, "Wait", "Saga was explicitly paused"),
            "SagaCompleted" | "RollbackCompleted" | "SagaAborted" => {
                (false, "Terminal", "Saga is already in a terminal state")
            }
            _ => (
                false,
                "Wait",
                "Unknown state, pausing for manual intervention",
            ),
        };

        if resumed {
            handle
                .append_event(saga_id, "SagaResumed", decision)
                .await?;
        }

        Ok(RecoveryDecisionReport {
            saga_id: saga_id.to_string(),
            resumed,
            decision: decision.to_string(),
            reason: reason.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::storage::StorageService;

    fn create_test_step(
        id: &str,
        fail_execute: bool,
        fail_verify: bool,
        policy: RecoveryPolicy,
    ) -> SagaStep {
        let name = format!("Step {}", id);
        let id = id.to_string();
        SagaStep {
            id,
            name,
            preconditions: vec![],
            execute: Box::new(move || {
                let fail = fail_execute;
                Box::pin(async move {
                    if fail {
                        Err("Execute Error".into())
                    } else {
                        Ok(())
                    }
                })
            }),
            verify: Box::new(move || {
                let fail = fail_verify;
                Box::pin(async move {
                    if fail {
                        Err("Verify Error".into())
                    } else {
                        Ok(())
                    }
                })
            }),
            compensate: Box::new(|| Box::pin(async move { Ok(()) })),
            expected_outputs: vec![],
            timeout_ms: 1000,
            retry_policy: policy,
            approval_policy: "".into(),
            required_capabilities: vec![],
            idempotency_key: "k".into(),
        }
    }

    #[tokio::test]
    async fn test_saga_forward_execution() {
        let service = StorageService::new_test().await;
        let platform = Arc::new(DataPlatform::new(service));
        platform.journal_handle().initialize().await.unwrap();

        let coord = SagaCoordinator::new(platform.clone());
        let steps = vec![
            create_test_step("1", false, false, RecoveryPolicy::Rollback),
            create_test_step("2", false, false, RecoveryPolicy::Rollback),
        ];

        let result = coord.execute_saga("saga_1", steps).await;
        assert!(result.is_ok());

        let events = platform
            .journal_handle()
            .get_stream("saga_1")
            .await
            .unwrap();
        assert_eq!(events.len(), 4); // Started, Step 1, Step 2, Completed
        assert_eq!(events[3].0, "SagaCompleted");
    }

    #[tokio::test]
    async fn test_saga_compensation_rollback() {
        let service = StorageService::new_test().await;
        let platform = Arc::new(DataPlatform::new(service));
        platform.journal_handle().initialize().await.unwrap();

        let coord = SagaCoordinator::new(platform.clone());
        let steps = vec![
            create_test_step("1", false, false, RecoveryPolicy::Rollback),
            create_test_step("2", false, true, RecoveryPolicy::Rollback), // Fails verify
        ];

        let result = coord.execute_saga("saga_2", steps).await;
        assert!(result.is_err());

        let events = platform
            .journal_handle()
            .get_stream("saga_2")
            .await
            .unwrap();
        // Started, Step1Completed, Step2VerifyFailed, RollbackStarted, Comp1Completed, RollbackCompleted
        assert_eq!(events.last().unwrap().0, "RollbackCompleted");
    }

    #[tokio::test]
    async fn test_saga_crash_recovery_rebuilds_state() {
        let service = StorageService::new_test().await;
        let platform = Arc::new(DataPlatform::new(service));
        platform.journal_handle().initialize().await.unwrap();

        platform
            .journal_handle()
            .append_event("saga_3", "SagaStarted", "{}")
            .await
            .unwrap();
        platform
            .journal_handle()
            .append_event("saga_3", "StepCompleted", "{}")
            .await
            .unwrap();

        let coord = SagaCoordinator::new(platform);
        let report = coord.resume_pending_sagas("saga_3").await.unwrap();

        assert!(report.resumed);
        assert_eq!(report.decision, "Continue");
    }
}
