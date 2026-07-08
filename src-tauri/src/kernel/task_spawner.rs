use crate::kernel::universal::RuntimeError;
use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;
use tokio::time::{timeout, Duration};
use tokio_util::sync::CancellationToken;

#[derive(Debug, Clone, Default)]
pub struct TaskMetrics {
    pub cpu_time_ms: u64,
    pub memory_bytes: u64,
}

pub struct TaskInfo {
    pub id: String,
    pub description: String,
    pub cancellation_token: CancellationToken,
    pub metrics: Arc<RwLock<TaskMetrics>>,
}

pub struct TaskSpawner {
    tasks: RwLock<HashMap<String, TaskInfo>>,
}

impl TaskSpawner {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            tasks: RwLock::new(HashMap::new()),
        })
    }

    pub async fn spawn<F, T>(
        self: &Arc<Self>,
        id: String,
        description: String,
        future: F,
        timeout_duration: Option<Duration>,
    ) -> JoinHandle<Result<T, RuntimeError>>
    where
        F: Future<Output = Result<T, RuntimeError>> + Send + 'static,
        T: Send + 'static,
    {
        let cancel_token = CancellationToken::new();
        let child_token = cancel_token.child_token();

        let metrics = Arc::new(RwLock::new(TaskMetrics::default()));

        let info = TaskInfo {
            id: id.clone(),
            description,
            cancellation_token: cancel_token,
            metrics: metrics.clone(),
        };

        self.tasks.write().await.insert(id.clone(), info);
        let spawner = self.clone();

        let task_id = id.clone();
        tokio::spawn(async move {
            let res = if let Some(d) = timeout_duration {
                tokio::select! {
                    _ = child_token.cancelled() => Err(RuntimeError::ValidationFailed("Task cancelled".into())),
                    res = timeout(d, future) => {
                        match res {
                            Ok(r) => r,
                            Err(_) => Err(RuntimeError::Timeout("Task timed out".into())),
                        }
                    }
                }
            } else {
                tokio::select! {
                    _ = child_token.cancelled() => Err(RuntimeError::ValidationFailed("Task cancelled".into())),
                    res = future => res,
                }
            };
            spawner.tasks.write().await.remove(&task_id);
            res
        })
    }

    pub async fn cancel(&self, id: &str) {
        if let Some(task) = self.tasks.read().await.get(id) {
            task.cancellation_token.cancel();
        }
    }
}
