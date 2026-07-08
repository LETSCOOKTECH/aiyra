use async_trait::async_trait;
use std::any::Any;
use std::sync::Arc;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::storage::SchedulerStorage;

#[derive(Debug, Clone)]
pub struct JobMetadata {
    pub job_id: String,
    pub spec: String,
    pub next_tick_ms: u64,
}

#[derive(Debug, Clone)]
pub struct TimingSlot {
    pub jobs: Vec<JobMetadata>,
}

pub struct HierarchicalTimingWheel {
    pub level1: Vec<TimingSlot>, // e.g. Seconds
    pub level2: Vec<TimingSlot>, // e.g. Minutes
    pub level3: Vec<TimingSlot>, // e.g. Hours
    pub current_tick_l1: usize,
    pub current_tick_l2: usize,
    pub current_tick_l3: usize,
    pub current_time_ms: u64,
}

impl Default for HierarchicalTimingWheel {
    fn default() -> Self {
        Self::new()
    }
}

impl HierarchicalTimingWheel {
    pub fn new() -> Self {
        Self {
            level1: vec![TimingSlot { jobs: vec![] }; 60],
            level2: vec![TimingSlot { jobs: vec![] }; 60],
            level3: vec![TimingSlot { jobs: vec![] }; 24],
            current_tick_l1: 0,
            current_tick_l2: 0,
            current_tick_l3: 0,
            current_time_ms: 0,
        }
    }
}

pub struct SchedulerService {
    storage: Arc<dyn SchedulerStorage>,
    wheel: tokio::sync::RwLock<HierarchicalTimingWheel>,
}

impl SchedulerService {
    pub fn new(storage: Arc<dyn SchedulerStorage>) -> Self {
        Self {
            storage,
            wheel: tokio::sync::RwLock::new(HierarchicalTimingWheel::new()),
        }
    }

    pub async fn schedule_job(
        &self,
        job_id: &str,
        spec: &str,
        payload: &[u8],
    ) -> Result<(), String> {
        self.storage.persist_job(job_id, spec, payload).await?;

        let mut wheel = self.wheel.write().await;
        // Simplified insert to current slot for now
        let tick = wheel.current_tick_l1;
        let slot = &mut wheel.level1[tick];
        slot.jobs.push(JobMetadata {
            job_id: job_id.to_string(),
            spec: spec.to_string(),
            next_tick_ms: 0,
        });
        Ok(())
    }

    pub async fn cancel_job(&self, job_id: &str) -> Result<(), String> {
        self.storage.delete_job(job_id).await
    }

    pub async fn list_jobs(&self) -> Result<Vec<JobMetadata>, String> {
        let mut all_jobs = vec![];
        let wheel = self.wheel.read().await;
        for slot in &wheel.level1 {
            all_jobs.extend(slot.jobs.clone());
        }
        Ok(all_jobs)
    }

    pub async fn tick(&self) {
        self.advance_time(1000).await; // default tick is 1s
    }

    pub async fn advance_time(&self, delta_ms: u64) {
        let mut wheel = self.wheel.write().await;
        wheel.current_time_ms += delta_ms;

        // Approximate advancement of ticks for simplicity
        let ticks = delta_ms / 1000;
        for _ in 0..ticks {
            wheel.current_tick_l1 = (wheel.current_tick_l1 + 1) % 60;
            if wheel.current_tick_l1 == 0 {
                wheel.current_tick_l2 = (wheel.current_tick_l2 + 1) % 60;
                if wheel.current_tick_l2 == 0 {
                    wheel.current_tick_l3 = (wheel.current_tick_l3 + 1) % 24;
                }
            }
        }
    }

    pub async fn set_time(&self, absolute_time_ms: u64) {
        let mut wheel = self.wheel.write().await;
        wheel.current_time_ms = absolute_time_ms;
        // In a real system, time jumps must re-evaluate all slots between old and new time,
        // or trigger a massive invalidation if moving backwards (DST change etc).
        // For testing, we just set the absolute time.
    }

    pub async fn get_time(&self) -> u64 {
        let wheel = self.wheel.read().await;
        wheel.current_time_ms
    }
}

pub struct SchedulerRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for SchedulerRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.scheduler")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.EventStream")), // It's EventStream, not event
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for SchedulerRuntime {
    fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty(&self.id.0)
    }
    fn id(&self) -> RuntimeId {
        self.id.clone()
    }

    fn dependencies(&self) -> &'static [RuntimeId] {
        self.dependencies
    }

    async fn initialize(&mut self, container: &ServiceContainer) -> Result<(), RuntimeError> {
        let storage = container
            .resolve::<crate::runtime::storage::SchedulerStorageImpl>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let service = Arc::new(SchedulerService::new(
            storage as Arc<dyn crate::runtime::storage::SchedulerStorage>,
        ));

        container
            .register(ServiceScope::Singleton, "SchedulerService", service)
            .await
            .map_err(|e| {
                RuntimeError::InitializationFailed(format!("Registration failed: {:?}", e))
            })?;

        Ok(())
    }

    async fn validate(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn self_test(&self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn start(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn pause(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn resume(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn stop(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn shutdown(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }
    async fn recover(&mut self) -> Result<(), RuntimeError> {
        Ok(())
    }

    async fn health_check(&self) -> RuntimeHealth {
        RuntimeHealth::Healthy(std::collections::HashMap::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
