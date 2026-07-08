use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConfidenceLevel {
    Low,
    Medium,
    High,
    Certain,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthState {
    pub component: String,
    pub symptoms: Vec<String>,
    pub evidence: Vec<String>,
    pub suggested_repair: Option<String>,
    pub confidence: ConfidenceLevel,
    pub is_healthy: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnosis {
    pub root_cause: String,
    pub severity: u8,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairPlan {
    pub actions: Vec<RepairAction>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RepairAction {
    RestartComponent(String),
    ClearCache(String),
    RebuildIndex,
    EscalateToUser,
}

pub struct UnifiedHealthManager {
    health_states: Arc<RwLock<HashMap<String, HealthState>>>,
    active_repairs: Arc<RwLock<HashMap<String, RepairPlan>>>,
}

impl Default for UnifiedHealthManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UnifiedHealthManager {
    pub fn new() -> Self {
        Self {
            health_states: Arc::new(RwLock::new(HashMap::new())),
            active_repairs: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn report_health(&self, state: HealthState) {
        let mut states = self.health_states.write().unwrap();
        let was_unhealthy = if let Some(existing) = states.get(&state.component) {
            !existing.is_healthy
        } else {
            false
        };

        let is_now_unhealthy = !state.is_healthy;
        states.insert(state.component.clone(), state.clone());

        if is_now_unhealthy && !was_unhealthy {
            self.trigger_reconciliation(&state);
        }
    }

    pub fn get_system_health(&self) -> Vec<HealthState> {
        let states = self.health_states.read().unwrap();
        states.values().cloned().collect()
    }

    fn trigger_reconciliation(&self, state: &HealthState) {
        println!(
            "Health Alert: {} is unhealthy. Symptoms: {:?}",
            state.component, state.symptoms
        );
        // 1. Diagnosis
        let diagnosis = self.diagnose(state);

        // 2. Repair Plan
        let plan = self.generate_repair_plan(&diagnosis);

        // 3. Execute Actions
        self.execute_repair_plan(state.component.clone(), plan);
    }

    fn diagnose(&self, state: &HealthState) -> Diagnosis {
        // AI/Heuristics layer would go here based on Evidence
        Diagnosis {
            root_cause: state
                .suggested_repair
                .clone()
                .unwrap_or_else(|| "Unknown".to_string()),
            severity: 1, // High severity
        }
    }

    fn generate_repair_plan(&self, diagnosis: &Diagnosis) -> RepairPlan {
        if diagnosis.root_cause.contains("restart") {
            RepairPlan {
                actions: vec![RepairAction::RestartComponent("unknown".to_string())],
            }
        } else {
            RepairPlan {
                actions: vec![RepairAction::EscalateToUser],
            }
        }
    }

    fn execute_repair_plan(&self, component: String, plan: RepairPlan) {
        println!(
            "Executing Repair Plan for {}: {:?}",
            component, plan.actions
        );
        self.active_repairs
            .write()
            .unwrap()
            .insert(component.clone(), plan);
        // In a real implementation, we would dispatch these to the Kernel/Scheduler
    }
}
