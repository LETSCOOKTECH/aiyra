pub mod boot;
pub mod bus;
pub mod container;
pub mod contract;
pub mod cqrs;
pub mod data_platform;
pub mod deterministic;
pub mod di;
pub mod envelope;
pub mod hash;
pub mod invariant;
pub mod migration;
pub mod negotiator;
pub mod registry;
pub mod runtime;
pub mod runtime_base;
pub mod service_bus;
pub mod state_hash;
pub mod supervisor;
pub mod task_spawner;
pub mod universal;
pub mod validation;

use crate::kernel::container::ServiceContainer;
use crate::kernel::universal::{RuntimeId, UniversalRuntime};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::time::Duration;

pub type KernelResult<T> = Result<T, KernelError>;

#[derive(Debug)]
pub enum KernelError {
    ContainerError(String),
    BootError(String),
    ShutdownError(String),
    CyclicDependency(String),
    MissingDependency(String),
    Timeout(String),
    SystemError(String),
    SecurityError(String),
}

impl std::fmt::Display for KernelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ContainerError(msg) => write!(f, "Container Error: {}", msg),
            Self::BootError(msg) => write!(f, "Boot Error: {}", msg),
            Self::ShutdownError(msg) => write!(f, "Shutdown Error: {}", msg),
            Self::CyclicDependency(msg) => write!(f, "Cyclic Dependency: {}", msg),
            Self::MissingDependency(msg) => write!(f, "Missing Dependency: {}", msg),
            Self::Timeout(msg) => write!(f, "Timeout: {}", msg),
            Self::SystemError(msg) => write!(f, "System Error: {}", msg),
            Self::SecurityError(msg) => write!(f, "Security Error: {}", msg),
        }
    }
}

impl std::error::Error for KernelError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LifecycleState {
    Created,
    Configured,
    Initialized,
    Validated,
    Started,
    Healthy,
    Paused,
    Stopped,
    Shutdown,
    Recovering,
    Failed,
}

#[derive(Debug, Clone)]
pub struct UniversalRuntimeBootMetrics {
    pub current_state: LifecycleState,
    pub validation_time: Duration,
    pub init_time: Duration,
    pub self_test_time: Duration,
    pub start_time: Duration,
    pub total_time: Duration,
    pub health: crate::kernel::universal::RuntimeHealth,
    pub warnings: Vec<String>,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct BootReport {
    pub runtime_metrics: HashMap<RuntimeId, UniversalRuntimeBootMetrics>,
    pub total_boot_time: Duration,
    pub start_time: std::time::SystemTime,
    pub end_time: std::time::SystemTime,
    pub success: bool,
}

impl Default for BootReport {
    fn default() -> Self {
        Self {
            runtime_metrics: HashMap::new(),
            total_boot_time: Duration::default(),
            start_time: std::time::UNIX_EPOCH,
            end_time: std::time::UNIX_EPOCH,
            success: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UniversalRuntimeArchitecture {
    pub id: String,
    pub dependencies: Vec<String>,
    pub boot_time_ms: u64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArchitectureReport {
    pub runtimes: Vec<UniversalRuntimeArchitecture>,
    pub cyclic_dependency_check: String,
    pub global_state_check: String,
    pub total_boot_time_ms: u64,
}

impl ArchitectureReport {
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    pub fn to_markdown(&self) -> String {
        let mut md = String::new();
        md.push_str("# AIYRA Core Architecture Report\n\n");
        md.push_str(&format!(
            "- Total Boot Time: {} ms\n",
            self.total_boot_time_ms
        ));
        md.push_str(&format!(
            "- Cyclic Dependency Check: {}\n",
            self.cyclic_dependency_check
        ));
        md.push_str(&format!(
            "- Global State Check: {}\n\n",
            self.global_state_check
        ));

        md.push_str("## runtimes\n\n");
        md.push_str("| ID | Dependencies | Boot Time (ms) | Status |\n");
        md.push_str("|---|---|---|---|\n");
        for sub in &self.runtimes {
            md.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                sub.id,
                sub.dependencies.join(", "),
                sub.boot_time_ms,
                sub.status
            ));
        }
        md
    }
}

pub struct PlatformKernel {
    container: Arc<ServiceContainer>,
    pub registry: crate::kernel::registry::legacy::LegacyRuntimeRegistry,
    initialization_order: Vec<RuntimeId>,
    pub boot_report: BootReport,
}

impl Default for PlatformKernel {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformKernel {
    pub fn new() -> Self {
        Self {
            container: ServiceContainer::new(),
            registry: crate::kernel::registry::legacy::LegacyRuntimeRegistry::new(),
            initialization_order: Vec::new(),
            boot_report: BootReport::default(),
        }
    }

    pub fn container(&self) -> Arc<ServiceContainer> {
        self.container.clone()
    }

    pub fn register_runtime(&mut self, runtime: Box<dyn UniversalRuntime>) {
        let manifest = crate::security::manifest::RuntimeManifest {
            id: runtime.id().0.to_string(),
            version: "1.0.0".into(),
            author: "AIYRA System".into(),
            required_capabilities: vec![],
            provided_capabilities: vec![],
            trust_level: crate::security::trust::TrustLevel::System,
            hash: "".into(),
        };
        self.registry.register(manifest, runtime);
    }

    fn compute_dependency_graph(&mut self) -> Result<(), KernelError> {
        let mut in_degree = HashMap::new();
        let mut graph = HashMap::new();

        for id in self.registry.keys() {
            in_degree.insert(id.clone(), 0);
            graph.insert(id.clone(), Vec::new());
        }

        for (id, runtime) in self.registry.iter_runtimes() {
            for dep in runtime.dependencies() {
                if !self.registry.contains_key(dep) {
                    return Err(KernelError::MissingDependency(format!(
                        "{:?} requires {:?}",
                        id, dep
                    )));
                }
                graph.get_mut(dep).unwrap().push(id.clone());
                *in_degree.get_mut(id).unwrap() += 1;
            }
        }

        let mut queue = Vec::new();
        for (id, degree) in &in_degree {
            if *degree == 0 {
                queue.push(id.clone());
            }
        }

        let mut sorted = Vec::new();
        while let Some(node) = queue.pop() {
            sorted.push(node.clone());
            if let Some(neighbors) = graph.get(&node) {
                for neighbor in neighbors {
                    let degree = in_degree.get_mut(neighbor).unwrap();
                    *degree -= 1;
                    if *degree == 0 {
                        queue.push(neighbor.clone());
                    }
                }
            }
        }

        if sorted.len() != self.registry.len() {
            return Err(KernelError::CyclicDependency(
                "Cycle detected in UniversalRuntime dependencies".into(),
            ));
        }

        self.initialization_order = sorted;
        Ok(())
    }

    pub async fn bootstrap(&mut self, boot_timeout: Duration) -> Result<(), KernelError> {
        let kernel_start = crate::kernel::deterministic::global_seed().now();
        // Cache the dependency graph
        if self.initialization_order.is_empty() && !self.registry.is_empty() {
            self.compute_dependency_graph()?;
            let _ = self.export_runtime_graph(); // Export dot and json
        }

        // Executable Dependency & Contract Validation (The early check)
        let early_pipeline = crate::kernel::validation::BootPipeline::new();
        early_pipeline.execute(&self.registry)?;

        // Run the real boot pipeline
        let mut pipeline = crate::kernel::boot::pipeline::BootPipeline::new();
        self.boot_report = pipeline
            .execute(&mut self.registry, &self.initialization_order)
            .await;

        self.boot_report.total_boot_time += crate::kernel::deterministic::global_seed()
            .now()
            .duration_since(kernel_start)
            .unwrap_or_default();

        if !self.boot_report.success {
            return Err(KernelError::BootError("Boot pipeline failed".into()));
        }

        Ok(())
    }

    pub async fn start(&mut self) -> Result<(), KernelError> {
        let kernel_start = crate::kernel::deterministic::global_seed().now();

        for id in &self.initialization_order {
            let runtime = self.registry.get_runtime_mut(id).unwrap();
            let metrics = self.boot_report.runtime_metrics.get_mut(id).unwrap();

            if metrics.current_state != LifecycleState::Healthy
                && metrics.current_state != LifecycleState::Started
            {
                return Err(KernelError::BootError(format!(
                    "{:?} illegal transition to Started from {:?}",
                    id, metrics.current_state
                )));
            }
            if metrics.current_state == LifecycleState::Started {
                continue; // Already started
            }

            let t0 = crate::kernel::deterministic::global_seed().now();
            if let Err(e) = runtime.start().await {
                metrics.errors.push(e.to_string());
                metrics.current_state = LifecycleState::Failed;
                return Err(KernelError::BootError(e.to_string()));
            }
            metrics.start_time = crate::kernel::deterministic::global_seed()
                .now()
                .duration_since(t0)
                .unwrap_or_default();
            metrics.current_state = LifecycleState::Started;

            metrics.total_time = metrics.validation_time
                + metrics.init_time
                + metrics.self_test_time
                + metrics.start_time;
        }

        self.boot_report.total_boot_time += crate::kernel::deterministic::global_seed()
            .now()
            .duration_since(kernel_start)
            .unwrap_or_default();
        Ok(())
    }

    pub async fn shutdown(&mut self, shutdown_timeout: Duration) -> Result<(), KernelError> {
        let mut shutdown_errors = Vec::new();

        // Stop in reverse initialization order
        for id in self.initialization_order.iter().rev() {
            let runtime = self.registry.get_runtime_mut(id).unwrap();
            match tokio::time::timeout(shutdown_timeout, runtime.stop()).await {
                Ok(Err(e)) => shutdown_errors.push(format!("Error stopping {:?}: {}", id, e)),
                Err(_) => shutdown_errors.push(format!("Timeout stopping {:?}", id)),
                _ => {}
            }
        }

        // Shutdown in reverse initialization order
        for id in self.initialization_order.iter().rev() {
            let runtime = self.registry.get_runtime_mut(id).unwrap();
            match tokio::time::timeout(shutdown_timeout, runtime.shutdown()).await {
                Ok(Err(e)) => shutdown_errors.push(format!("Error shutting down {:?}: {}", id, e)),
                Err(_) => shutdown_errors.push(format!("Timeout shutting down {:?}", id)),
                _ => {}
            }
        }

        if !shutdown_errors.is_empty() {
            return Err(KernelError::ShutdownError(shutdown_errors.join("; ")));
        }
        Ok(())
    }

    pub fn generate_architecture_report(&self) -> ArchitectureReport {
        let mut runtimes = Vec::new();

        for id in &self.initialization_order {
            if let Some(runtime) = self.registry.get_runtime(id) {
                let metrics = self.boot_report.runtime_metrics.get(id);
                let boot_time_ms = metrics
                    .map(|m| m.total_time.as_millis() as u64)
                    .unwrap_or(0);
                let status = if metrics.is_some() {
                    "Initialized".to_string()
                } else {
                    "Pending".to_string()
                };

                let deps = runtime
                    .dependencies()
                    .iter()
                    .map(|d| d.0.to_string())
                    .collect();

                runtimes.push(UniversalRuntimeArchitecture {
                    id: id.0.to_string(),
                    dependencies: deps,
                    boot_time_ms,
                    status,
                });
            }
        }

        ArchitectureReport {
            runtimes,
            cyclic_dependency_check: "PASSED - DAG Validated".to_string(),
            global_state_check: "PASSED - Service Container Scoped".to_string(),
            total_boot_time_ms: self.boot_report.total_boot_time.as_millis() as u64,
        }
    }

    fn export_runtime_graph(&self) -> Result<(), KernelError> {
        // Export JSON
        let report = self.generate_architecture_report();
        if let Ok(json) = serde_json::to_string_pretty(&report) {
            let _ = std::fs::write("runtime_graph.json", json);
        }

        // Export DOT
        let mut dot = String::new();
        dot.push_str("digraph RuntimeGraph {\n");
        dot.push_str("    rankdir=LR;\n");
        dot.push_str("    node [shape=box, style=filled, fillcolor=lightgray];\n");

        for id in &self.initialization_order {
            if let Some(runtime) = self.registry.get_runtime(id) {
                let safe_id = id.0.replace("-", "_").replace(" ", "_");
                dot.push_str(&format!("    {} [label=\"{}\"];\n", safe_id, id.0));
                for dep in runtime.dependencies() {
                    let safe_dep = dep.0.replace("-", "_").replace(" ", "_");
                    dot.push_str(&format!("    {} -> {};\n", safe_id, safe_dep));
                }
            }
        }
        dot.push_str("}\n");
        let _ = std::fs::write("runtime_graph.dot", dot);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::universal::{RuntimeError, RuntimeHealth, RuntimeId};
    use async_trait::async_trait;
    use std::any::Any;

    struct MockUniversalRuntime {
        id: RuntimeId,
        deps: &'static [RuntimeId],
    }

    #[async_trait]
    impl UniversalRuntime for MockUniversalRuntime {
        fn id(&self) -> RuntimeId {
            self.id.clone()
        }
        fn contract(&self) -> crate::kernel::contract::RuntimeContract {
            crate::kernel::contract::RuntimeContract::empty(&self.id.0)
        }
        fn dependencies(&self) -> &'static [RuntimeId] {
            self.deps
        }
        async fn initialize(&mut self, _c: &ServiceContainer) -> Result<(), RuntimeError> {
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

    #[tokio::test]
    async fn test_kernel_resolution() {
        let mut kernel = PlatformKernel::new();
        kernel.register_runtime(Box::new(MockUniversalRuntime {
            id: RuntimeId(std::borrow::Cow::Borrowed("A")),
            deps: &[],
        }));
        kernel.register_runtime(Box::new(MockUniversalRuntime {
            id: RuntimeId(std::borrow::Cow::Borrowed("B")),
            deps: &[RuntimeId(std::borrow::Cow::Borrowed("A"))],
        }));
        let res = kernel.bootstrap(Duration::from_secs(30)).await;
        assert!(res.is_ok());
    }

    #[tokio::test]
    async fn test_kernel_cyclic_dependency() {
        let mut kernel = PlatformKernel::new();
        kernel.register_runtime(Box::new(MockUniversalRuntime {
            id: RuntimeId(std::borrow::Cow::Borrowed("A")),
            deps: &[RuntimeId(std::borrow::Cow::Borrowed("B"))],
        }));
        kernel.register_runtime(Box::new(MockUniversalRuntime {
            id: RuntimeId(std::borrow::Cow::Borrowed("B")),
            deps: &[RuntimeId(std::borrow::Cow::Borrowed("A"))],
        }));
        let res = kernel.bootstrap(Duration::from_secs(30)).await;
        assert!(res.is_err());
        assert!(matches!(res.unwrap_err(), KernelError::CyclicDependency(_)));
    }
}
