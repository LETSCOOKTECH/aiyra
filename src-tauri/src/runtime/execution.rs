use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::any::Any;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::kernel::container::{ServiceContainer, ServiceScope};
use crate::kernel::contract::RuntimeContract;
use crate::kernel::universal::{
    EmptyConfig, RuntimeError, RuntimeFactory, RuntimeHealth, RuntimeId, UniversalRuntime,
};
use crate::runtime::capability::CapabilityService;
use crate::runtime::config::Configuration;
use crate::runtime::policy::{PolicyRule, PolicyService};
use crate::runtime::workspace::WorkspaceManifest;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum NodeState {
    Pending,
    Blocked,
    Ready,
    Reserved,
    Running,
    Verifying,
    Completed,
    Failed,
    Repair,
    Compensation,
    Rollback,
    Retry,
    Timeout,
    Cancelling,
    Cancelled,
    Escalated,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum PriorityQueue {
    Critical,
    High,
    Normal,
    Background,
    Idle,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub node_id: String,
    pub requires_success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RetryStrategy {
    pub max_attempts: u32,
    pub backoff_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionNode {
    pub id: String,
    pub action_type: String,
    pub payload: String,
    pub dependencies: Vec<Dependency>,
    pub retry_strategy: Option<RetryStrategy>,
    pub state: NodeState,
    pub result: Option<String>,
    /// Tracks how many retry attempts have been consumed.
    /// Used by crash recovery to avoid resetting exhausted retries.
    pub attempts_consumed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionEdge {
    pub from_node: String,
    pub to_node: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Checkpoint {
    pub id: String,
    pub timestamp: u64,
    pub state_data: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionGraph {
    pub id: String,
    pub goal: String,
    pub nodes: std::collections::HashMap<String, ExecutionNode>,
    pub edges: Vec<ExecutionEdge>,
    pub checkpoints: Vec<Checkpoint>,
}

impl ExecutionGraph {
    pub fn new(goal: String) -> Self {
        Self {
            id: crate::kernel::deterministic::global_seed().generate_id("graph"),
            goal,
            nodes: std::collections::HashMap::new(),
            edges: Vec::new(),
            checkpoints: Vec::new(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextSnapshot {
    pub execution_id: String,
    pub timestamp: u64,
    pub workspace: WorkspaceManifest,
    pub config: Configuration,
    pub policies: Vec<PolicyRule>,
    pub budget_state: String,
    pub scheduler_state: String,
    pub trace_id: String,
    pub artifact_refs: Vec<String>,
    pub memory_refs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum JournalEvent {
    ExecutionStarted {
        id: String,
        goal: String,
    },
    TaskAdded {
        task_id: String,
        description: String,
    },
    TaskCompleted {
        task_id: String,
        result: String,
    },
    CapabilityRequested {
        capability: String,
    },
    ExecutionPaused,
    ExecutionResumed,
    ExecutionFailed {
        error: String,
    },
}

pub struct ExecutionJournal {
    pub execution_id: String,
    pub events: Vec<JournalEvent>,
    pub snapshot: ContextSnapshot,
}

pub struct ExecutionService {
    active_journals: RwLock<std::collections::HashMap<String, ExecutionJournal>>,
    active_graphs: RwLock<std::collections::HashMap<String, ExecutionGraph>>,

    // OS Execution Queues
    _ready_queues: RwLock<
        std::collections::HashMap<PriorityQueue, std::collections::VecDeque<(String, String)>>,
    >, // (graph_id, node_id)

    policy: Arc<PolicyService>,
    capability: Arc<CapabilityService>,
}

impl ExecutionService {
    pub async fn start_execution(&self, goal: String, snapshot: ContextSnapshot) -> String {
        let id = snapshot.execution_id.clone();
        let journal = ExecutionJournal {
            execution_id: id.clone(),
            events: vec![JournalEvent::ExecutionStarted {
                id: id.clone(),
                goal,
            }],
            snapshot,
        };
        self.active_journals
            .write()
            .await
            .insert(id.clone(), journal);
        id
    }

    pub async fn append_event(
        &self,
        execution_id: &str,
        event: JournalEvent,
    ) -> Result<(), String> {
        let mut journals = self.active_journals.write().await;
        if let Some(journal) = journals.get_mut(execution_id) {
            journal.events.push(event.clone());
            Ok(())
        } else {
            Err("Execution ID not found".to_string())
        }
    }

    pub async fn get_journal(&self, execution_id: &str) -> Option<ExecutionJournal> {
        self.active_journals
            .read()
            .await
            .get(execution_id)
            .map(|j| ExecutionJournal {
                execution_id: j.execution_id.clone(),
                events: j.events.clone(),
                snapshot: j.snapshot.clone(),
            })
    }

    pub async fn register_graph(&self, graph: ExecutionGraph) -> Result<(), String> {
        self.active_graphs
            .write()
            .await
            .insert(graph.id.clone(), graph);
        Ok(())
    }

    pub async fn get_graph(&self, id: &str) -> Option<ExecutionGraph> {
        self.active_graphs.read().await.get(id).cloned()
    }

    #[allow(clippy::match_like_matches_macro)]
    pub async fn transition_node_state(
        &self,
        graph_id: &str,
        node_id: &str,
        new_state: NodeState,
    ) -> Result<(), String> {
        let mut graphs = self.active_graphs.write().await;
        if let Some(graph) = graphs.get_mut(graph_id) {
            if let Some(node) = graph.nodes.get_mut(node_id) {
                // Simplified strict progression per CTO mandated lifecycle
                let valid = match (&node.state, &new_state) {
                    (NodeState::Pending, NodeState::Blocked) => true,
                    (NodeState::Pending, NodeState::Ready) => true,
                    (NodeState::Blocked, NodeState::Ready) => true,
                    (NodeState::Ready, NodeState::Reserved) => true,
                    (NodeState::Reserved, NodeState::Running) => true,
                    (NodeState::Running, NodeState::Verifying) => true,
                    (NodeState::Running, NodeState::Failed) => true,
                    (NodeState::Running, NodeState::Timeout) => true,
                    (NodeState::Running, NodeState::Cancelling) => true,
                    (NodeState::Verifying, NodeState::Completed) => true,
                    (NodeState::Verifying, NodeState::Repair) => true,
                    (NodeState::Verifying, NodeState::Failed) => true,
                    (NodeState::Failed, NodeState::Repair) => true,
                    (NodeState::Repair, NodeState::Compensation) => true,
                    (NodeState::Repair, NodeState::Retry) => true,
                    (NodeState::Compensation, NodeState::Rollback) => true,
                    (NodeState::Rollback, NodeState::Retry) => true,
                    (NodeState::Retry, NodeState::Running) => true,
                    (NodeState::Timeout, NodeState::Retry) => true,
                    (NodeState::Timeout, NodeState::Escalated) => true,
                    (NodeState::Cancelling, NodeState::Cancelled) => true,
                    _ => false,
                };

                if valid {
                    node.state = new_state;
                    Ok(())
                } else {
                    Err(format!(
                        "Invalid state transition from {:?} to {:?}",
                        node.state, new_state
                    ))
                }
            } else {
                Err("Node not found".to_string())
            }
        } else {
            Err("Graph not found".to_string())
        }
    }

    pub async fn cancel_graph(&self, graph_id: &str) -> Result<(), String> {
        // Collect transitions needed — we can't mutate while iterating.
        let transitions: Vec<(String, NodeState)>;
        {
            let graphs = self.active_graphs.read().await;
            let graph = graphs.get(graph_id).ok_or("Graph not found")?;
            transitions = graph
                .nodes
                .iter()
                .filter_map(|(node_id, node)| {
                    match node.state {
                        NodeState::Pending
                        | NodeState::Blocked
                        | NodeState::Ready
                        | NodeState::Reserved => {
                            // These can go directly to Cancelled without Cancelling step
                            Some((node_id.clone(), NodeState::Cancelled))
                        }
                        NodeState::Running
                        | NodeState::Verifying
                        | NodeState::Repair
                        | NodeState::Compensation
                        | NodeState::Retry => {
                            // Active nodes must go through Cancelling first
                            Some((node_id.clone(), NodeState::Cancelling))
                        }
                        _ => None,
                    }
                })
                .collect();
        }

        // Apply transitions via the state machine to preserve invariants.
        for (node_id, new_state) in transitions {
            // Best-effort: if a transition is invalid (e.g., concurrent change), log and continue.
            if let Err(e) = self
                .transition_node_state(graph_id, &node_id, new_state)
                .await
            {
                eprintln!(
                    "[ExecutionService] cancel_graph: transition failed for {}: {}",
                    node_id, e
                );
            }
        }
        Ok(())
    }

    pub async fn check_policy(
        &self,
        action: &crate::runtime::policy::PolicyAction,
    ) -> crate::runtime::policy::PolicyDecision {
        self.policy.evaluate(action).await
    }

    pub async fn negotiate_capability(
        &self,
        cap_name: &str,
    ) -> Option<crate::runtime::capability::Capability> {
        self.capability.resolve(cap_name).await
    }

    pub async fn add_checkpoint(
        &self,
        graph_id: &str,
        checkpoint: Checkpoint,
    ) -> Result<(), String> {
        let mut graphs = self.active_graphs.write().await;
        if let Some(graph) = graphs.get_mut(graph_id) {
            graph.checkpoints.push(checkpoint);
            Ok(())
        } else {
            Err("Graph not found".to_string())
        }
    }

    // --- Phase 3: Reliability & Resource Management ---

    /// Detects cycles in the execution graph to prevent deadlocks (Concurrency Validation)
    pub async fn validate_concurrency_no_deadlocks(&self, graph_id: &str) -> Result<(), String> {
        let graphs = self.active_graphs.read().await;
        let graph = graphs.get(graph_id).ok_or("Graph not found")?;

        let mut visited = std::collections::HashSet::new();
        let mut recursion_stack = std::collections::HashSet::new();

        fn has_cycle(
            node_id: &str,
            graph: &ExecutionGraph,
            visited: &mut std::collections::HashSet<String>,
            recursion_stack: &mut std::collections::HashSet<String>,
        ) -> bool {
            visited.insert(node_id.to_string());
            recursion_stack.insert(node_id.to_string());

            if let Some(node) = graph.nodes.get(node_id) {
                for dep in &node.dependencies {
                    let dep_id = &dep.node_id;
                    if !visited.contains(dep_id) {
                        if has_cycle(dep_id, graph, visited, recursion_stack) {
                            return true;
                        }
                    } else if recursion_stack.contains(dep_id) {
                        return true;
                    }
                }
            }

            recursion_stack.remove(node_id);
            false
        }

        for node_id in graph.nodes.keys() {
            if !visited.contains(node_id)
                && has_cycle(node_id, graph, &mut visited, &mut recursion_stack)
            {
                return Err(format!(
                    "Deadlock detected: Cycle involving node {}",
                    node_id
                ));
            }
        }

        Ok(())
    }

    /// Cleans up resources allocated to a node (preventing zombie processes/files)
    pub async fn cleanup_resources(&self, graph_id: &str, node_id: &str) -> Result<(), String> {
        // In a real OS, this would kill pids, delete temp files, and release memory allocations.
        // For the skeleton, we log the cleanup action.
        let mut graphs = self.active_graphs.write().await;
        if let Some(graph) = graphs.get_mut(graph_id) {
            if let Some(node) = graph.nodes.get_mut(node_id) {
                // Ensure state is terminal before cleanup
                match node.state {
                    NodeState::Failed
                    | NodeState::Cancelled
                    | NodeState::Timeout
                    | NodeState::Completed => {
                        // Release locks, handles, temp dirs
                        Ok(())
                    }
                    _ => Err("Cannot cleanup resources for an active node".to_string()),
                }
            } else {
                Err("Node not found".to_string())
            }
        } else {
            Err("Graph not found".to_string())
        }
    }

    /// Crash Matrix Recovery: Restores graph states after a simulated or actual system crash.
    /// Only resets nodes that have remaining retry attempts — nodes with exhausted retries
    /// are marked Failed to prevent infinite retry loops after repeated crashes.
    pub async fn recover_from_crash(&self) -> Result<usize, String> {
        let mut graphs = self.active_graphs.write().await;
        let mut recovered_count = 0;

        for (_, graph) in graphs.iter_mut() {
            for (_, node) in graph.nodes.iter_mut() {
                // Any node that was running during a crash must be reset to a recoverable state
                match node.state {
                    NodeState::Running
                    | NodeState::Verifying
                    | NodeState::Cancelling
                    | NodeState::Reserved => {
                        let can_retry = node
                            .retry_strategy
                            .as_ref()
                            .map(|s| node.attempts_consumed < s.max_attempts)
                            .unwrap_or(false);

                        if can_retry {
                            node.state = NodeState::Retry;
                            node.attempts_consumed += 1;
                        } else {
                            // Retries exhausted or no retry strategy — fail permanently
                            node.state = NodeState::Failed;
                        }
                        recovered_count += 1;
                    }
                    _ => {}
                }
            }
        }
        Ok(recovered_count)
    }

    // --- Execution Queue & Dependency Resolution ---

    pub async fn resolve_dependencies(&self, graph_id: &str) -> Result<(), String> {
        let mut ready_nodes = Vec::new();
        {
            let graphs = self.active_graphs.read().await;
            let graph = graphs.get(graph_id).ok_or("Graph not found")?;

            for (node_id, node) in &graph.nodes {
                if node.state == NodeState::Blocked {
                    let mut all_satisfied = true;
                    for dep in &node.dependencies {
                        if let Some(dep_node) = graph.nodes.get(&dep.node_id) {
                            if dep.requires_success {
                                if dep_node.state != NodeState::Completed {
                                    all_satisfied = false;
                                    break;
                                }
                            } else {
                                if dep_node.state != NodeState::Completed
                                    && dep_node.state != NodeState::Failed
                                {
                                    all_satisfied = false;
                                    break;
                                }
                            }
                        } else {
                            // Missing dependency node -> can't resolve
                            all_satisfied = false;
                            break;
                        }
                    }
                    if all_satisfied {
                        ready_nodes.push(node_id.clone());
                    }
                }
            }
        }

        // Transition and enqueue
        for node_id in ready_nodes {
            if self
                .transition_node_state(graph_id, &node_id, NodeState::Ready)
                .await
                .is_ok()
            {
                self.enqueue_node(graph_id, &node_id, PriorityQueue::Normal)
                    .await;
            }
        }
        Ok(())
    }

    pub async fn enqueue_node(&self, graph_id: &str, node_id: &str, priority: PriorityQueue) {
        let mut queues = self._ready_queues.write().await;
        if let Some(q) = queues.get_mut(&priority) {
            let entry = (graph_id.to_string(), node_id.to_string());
            if !q.contains(&entry) {
                q.push_back(entry);
            }
        }
    }

    pub async fn dequeue_node(&self) -> Option<(PriorityQueue, String, String)> {
        let mut queues = self._ready_queues.write().await;
        // Priority order
        let priorities = [
            PriorityQueue::Critical,
            PriorityQueue::High,
            PriorityQueue::Normal,
            PriorityQueue::Background,
            PriorityQueue::Idle,
        ];
        for p in priorities {
            if let Some(q) = queues.get_mut(&p) {
                if let Some((g_id, n_id)) = q.pop_front() {
                    return Some((p, g_id, n_id));
                }
            }
        }
        None
    }
}

pub struct ExecutionRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for ExecutionRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.execution")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.workspace")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.policy")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.capability")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for ExecutionRuntime {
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
        let policy = container
            .resolve::<PolicyService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let capability = container
            .resolve::<CapabilityService>(ServiceScope::Singleton)
            .await
            .map_err(|e| RuntimeError::DependencyMissing(format!("Dependency missing: {:?}", e)))?;

        let mut ready_queues = std::collections::HashMap::new();
        ready_queues.insert(PriorityQueue::Critical, std::collections::VecDeque::new());
        ready_queues.insert(PriorityQueue::High, std::collections::VecDeque::new());
        ready_queues.insert(PriorityQueue::Normal, std::collections::VecDeque::new());
        ready_queues.insert(PriorityQueue::Background, std::collections::VecDeque::new());
        ready_queues.insert(PriorityQueue::Idle, std::collections::VecDeque::new());

        let service = Arc::new(ExecutionService {
            active_journals: RwLock::new(std::collections::HashMap::new()),
            active_graphs: RwLock::new(std::collections::HashMap::new()),
            _ready_queues: RwLock::new(ready_queues),
            policy,
            capability,
        });

        container
            .register(ServiceScope::Singleton, "ExecutionService", service)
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
        let mut metrics = std::collections::HashMap::new();
        metrics.insert("active_executions".to_string(), "0".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
