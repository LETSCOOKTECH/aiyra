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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PolicyAction {
    Tool(String),
    Model(String),
    Network(String),
    FileRead(String),
    FileWrite(String),
    Browser(String),
    Workspace(String),
    Plugin(String),
    Mcp(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PolicyDecision {
    Allowed,
    Denied(String),
    PromptUser(String),
    AskOnce(String),
    Quota {
        limit: u32,
        used: u32,
    },
    RateLimit {
        requests_per_minute: u32,
        current: u32,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyRule {
    pub id: String,
    pub action_pattern: String, // simple prefix match for MVP
    pub decision: PolicyDecision,
}

#[async_trait]
pub trait PolicyStore: Send + Sync {
    async fn get_rules(&self) -> Result<Vec<PolicyRule>, String>;
    async fn add_rule(&self, rule: PolicyRule) -> Result<(), String>;
}

// Evaluation Engine
pub struct PolicyService {
    store: Arc<dyn PolicyStore>,
}

impl PolicyService {
    pub async fn evaluate(&self, action: &PolicyAction) -> PolicyDecision {
        let action_str = match action {
            PolicyAction::Tool(s) => format!("tool:{}", s),
            PolicyAction::Model(s) => format!("model:{}", s),
            PolicyAction::Network(s) => format!("network:{}", s),
            PolicyAction::FileRead(s) => format!("file_read:{}", s),
            PolicyAction::FileWrite(s) => format!("file_write:{}", s),
            PolicyAction::Browser(s) => format!("browser:{}", s),
            PolicyAction::Workspace(s) => format!("workspace:{}", s),
            PolicyAction::Plugin(s) => format!("plugin:{}", s),
            PolicyAction::Mcp(s) => format!("mcp:{}", s),
        };

        let rules = self.store.get_rules().await.unwrap_or_default();

        for rule in rules {
            if action_str.starts_with(&rule.action_pattern) {
                // Log to Audit Trail
                self.audit_log(&action_str, &rule.decision).await;
                return rule.decision;
            }
        }

        // Default Deny
        let default_deny = PolicyDecision::Denied("Default Deny".to_string());
        self.audit_log(&action_str, &default_deny).await;
        default_deny
    }

    async fn audit_log(&self, action: &str, decision: &PolicyDecision) {
        // This should interface with TraceStorage or similar Audit Trail
        // For now we simulate an audit log
        println!("[AUDIT] Action: {} | Decision: {:?}", action, decision);
    }
}

// In-Memory MVP Policy Store
pub struct InMemoryPolicyStore {
    rules: RwLock<Vec<PolicyRule>>,
}

#[async_trait]
impl PolicyStore for InMemoryPolicyStore {
    async fn get_rules(&self) -> Result<Vec<PolicyRule>, String> {
        Ok(self.rules.read().await.clone())
    }

    async fn add_rule(&self, rule: PolicyRule) -> Result<(), String> {
        self.rules.write().await.push(rule);
        Ok(())
    }
}

pub struct PolicyRuntime {
    id: RuntimeId,
    dependencies: &'static [RuntimeId],
}

impl RuntimeFactory for PolicyRuntime {
    type Config = EmptyConfig;
    fn new(_config: Self::Config) -> Self {
        Self {
            id: RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.policy")),
            dependencies: &[
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.configuration")),
                RuntimeId(std::borrow::Cow::Borrowed("aiyra.core.storage")),
            ],
        }
    }
}

#[async_trait]
impl UniversalRuntime for PolicyRuntime {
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
        // Ensure storage is present although we use InMemoryStore for this phase MVP

        let store = Arc::new(InMemoryPolicyStore {
            rules: RwLock::new(vec![PolicyRule {
                id: "default_allow_internal".to_string(),
                action_pattern: "tool:internal".to_string(),
                decision: PolicyDecision::Allowed,
            }]),
        });

        let service = Arc::new(PolicyService { store });

        container
            .register(ServiceScope::Singleton, "PolicyService", service)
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
        metrics.insert("rules_loaded".to_string(), "1".to_string());
        RuntimeHealth::Healthy(metrics)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}
