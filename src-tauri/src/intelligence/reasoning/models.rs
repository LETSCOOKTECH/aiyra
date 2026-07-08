use crate::runtime::object::id::UniversalID;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Standard metadata for all Reasoning artifacts to ensure versioning and schema migrations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReasoningMetadata {
    pub schema_version: String,
    pub runtime_version: String,
    pub reasoning_version: String,
}

impl Default for ReasoningMetadata {
    fn default() -> Self {
        Self {
            schema_version: "1.0".to_string(),
            runtime_version: "1.0".to_string(),
            reasoning_version: "1.0".to_string(),
        }
    }
}

/// Represents the Mission intent passed into the reasoning layer.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CanonicalGoal {
    pub intent: String,
    pub constraints: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GoalAnalysis {
    pub meta: ReasoningMetadata,
    pub decomposed_goals: Vec<String>,
    pub priorities: HashMap<String, f32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FactType {
    Knowledge,
    Metric,
    Policy,
    Capability,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum FactSource {
    Graph,
    Context,
    External,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Fact {
    pub id: UniversalID,
    pub description: String,
    pub fact_type: FactType,
    pub source: FactSource,
    pub strength: f32,
    pub validity: f32,
    pub lifetime: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Unknown {
    pub description: String,
    pub missing_evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RelevantFacts {
    pub meta: ReasoningMetadata,
    pub facts: Vec<Fact>,
    pub unknowns: Vec<Unknown>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReasoningProvenance {
    pub evidence: Vec<UniversalID>, // Fact IDs
    pub queries_used: Vec<String>,
    pub knowledge_objects: Vec<UniversalID>,
    pub confidence_source: String,
    pub reasoning_rule: String,
    pub logical_timestamp: u64,
    pub execution_seed: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Hypothesis {
    pub meta: ReasoningMetadata,
    pub id: UniversalID,
    pub theory: String,
    pub provenance: ReasoningProvenance,
    pub confidence: f32,
    pub assumptions: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Contradiction {
    pub conflicting_hypotheses: Vec<UniversalID>,
    pub resolution: String,
    pub resolved_hypothesis: Option<UniversalID>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Alternative {
    pub meta: ReasoningMetadata,
    pub id: UniversalID,
    pub hypothesis_id: UniversalID,
    pub proposed_strategy: String,
    pub advantages: Vec<String>,
    pub disadvantages: Vec<String>,
    pub risk_estimate: f32,
    pub expected_cost: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DecisionCriterion {
    pub name: String,
    pub weight: f32,
    pub score: f32,
    pub reason: String,
    pub evidence: Vec<UniversalID>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Decision {
    pub meta: ReasoningMetadata,
    pub alternative_id: UniversalID,
    pub criteria: Vec<DecisionCriterion>,
    pub total_weighted_score: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ConfidenceReport {
    pub meta: ReasoningMetadata,
    pub evidence_quality: f32,
    pub knowledge_completeness: f32,
    pub unknown_count: usize,
    pub contradiction_count: usize,
    pub verification_coverage: f32,
    pub historical_reliability: f32,
    pub reasoning_depth: f32,
    pub policy_compliance: f32,
    pub capability_certainty: f32,
    pub overall_confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AbstractStrategy {
    pub meta: ReasoningMetadata,
    pub decision_id: UniversalID,
    pub abstract_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ReflectionReport {
    pub meta: ReasoningMetadata,
    pub lessons: Vec<String>,
    pub failures: Vec<String>,
    pub successes: Vec<String>,
    pub assumption_accuracy: f32,
    pub confidence_accuracy: f32,
    pub future_recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LearningCandidate {
    pub meta: ReasoningMetadata,
    pub reflection_id: UniversalID,
    pub proposed_memory_updates: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RepairPlan {
    pub meta: ReasoningMetadata,
    pub failed_strategy_id: UniversalID,
    pub alternative_abstract_steps: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DecisionNode {
    pub id: UniversalID,
    pub node_type: String, // "Fact", "Hypothesis", "Decision", etc.
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DecisionEdge {
    pub source: UniversalID,
    pub target: UniversalID,
    pub relationship: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DecisionTrace {
    pub meta: ReasoningMetadata,
    pub nodes: Vec<DecisionNode>,
    pub edges: Vec<DecisionEdge>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ExplainabilityBundle {
    pub meta: ReasoningMetadata,
    pub mission_id: UniversalID,
    pub snapshot_id: UniversalID,
    pub trace: DecisionTrace,
    // Typically these would just be IDs to retrieve the full objects,
    // or embedding the objects themselves for an offline trace.
    // For simplicity, we reference the final decisions here.
    pub final_decision_id: UniversalID,
    pub strategy_id: UniversalID,
}
