use crate::kernel::boot::planner::ExecutionPlan;
use crate::kernel::universal::RuntimeId;
use crate::kernel::{KernelError, KernelResult};
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::{Mutex, Notify};
use tokio::task::JoinSet;
use tokio::time::{timeout, Duration};

pub struct BootScheduler {
    plan: ExecutionPlan,
    max_retries: u32,
    node_timeout: Duration,
}

impl BootScheduler {
    pub fn new(plan: ExecutionPlan) -> Self {
        Self {
            plan,
            max_retries: 3,
            node_timeout: Duration::from_secs(30),
        }
    }

    pub async fn execute_all<F, Fut>(&mut self, executor: F) -> KernelResult<()>
    where
        F: Fn(RuntimeId) -> Fut + Send + Sync + Clone + 'static,
        Fut: std::future::Future<Output = KernelResult<()>> + Send + 'static,
    {
        let mut join_set = JoinSet::new();

        let indegrees = Arc::new(Mutex::new(self.plan.indegrees.clone()));
        let adj_list = Arc::new(self.plan.adj_list.clone());
        let notify = Arc::new(Notify::new());

        let total_nodes = self.plan.sorted_nodes.len();
        let completed = Arc::new(Mutex::new(0usize));
        let mut spawned = HashSet::new();

        loop {
            let mut just_spawned = false;

            {
                let mut degs = indegrees.lock().await;
                let c = *completed.lock().await;

                if c == total_nodes {
                    break;
                }

                for id in &self.plan.sorted_nodes {
                    if !spawned.contains(id) && degs.get(id) == Some(&0) {
                        spawned.insert(id.clone());
                        just_spawned = true;

                        let exec_clone = executor.clone();
                        let node_id = id.clone();
                        let max_retries = self.max_retries;
                        let node_timeout = self.node_timeout;

                        let deg_ref = Arc::clone(&indegrees);
                        let adj_ref = Arc::clone(&adj_list);
                        let notify_ref = Arc::clone(&notify);
                        let comp_ref = Arc::clone(&completed);

                        join_set.spawn(async move {
                            let mut attempts = 0;
                            let res = loop {
                                attempts += 1;
                                match timeout(node_timeout, exec_clone(node_id.clone())).await {
                                    Ok(Ok(())) => break Ok(node_id.clone()),
                                    Ok(Err(e)) => {
                                        if attempts >= max_retries {
                                            break Err(KernelError::BootError(format!(
                                                "Failed to execute {:?}: {}",
                                                node_id, e
                                            )));
                                        }
                                    }
                                    Err(_) => {
                                        if attempts >= max_retries {
                                            break Err(KernelError::Timeout(format!(
                                                "Timeout executing {:?}",
                                                node_id
                                            )));
                                        }
                                    }
                                }
                            };

                            if let Ok(id) = &res {
                                let mut d = deg_ref.lock().await;
                                if let Some(children) = adj_ref.get(id) {
                                    for child in children {
                                        if let Some(count) = d.get_mut(child) {
                                            *count -= 1;
                                        }
                                    }
                                }
                                *comp_ref.lock().await += 1;
                                notify_ref.notify_waiters();
                            }

                            res
                        });
                    }
                }
            }

            if !just_spawned {
                tokio::select! {
                    res = join_set.join_next() => {
                        match res {
                            Some(Ok(Ok(_))) => {} // Handled in task
                            Some(Ok(Err(e))) => return Err(e), // Propagate error immediately
                            Some(Err(e)) => return Err(KernelError::BootError(format!("Join error: {}", e))),
                            None => {}
                        }
                    }
                    _ = notify.notified() => {} // Dependencies updated
                }
            }
        }

        Ok(())
    }
}
