use crate::intelligence::reasoning::metrics::{MetricsEmitter, RuntimeMetrics};
use crate::intelligence::reasoning::models::*;
use crate::intelligence::reasoning::rules::RulesEngine;
use crate::intelligence::reasoning::session::ReasoningSession;
use crate::runtime::object::id::ObjectType;
use std::sync::Arc;

/// Formal contract for all Reasoning Runtimes (Refinement 3).
/// Every reasoning layer must strictly define its inputs, outputs, failures, and events.
pub trait ReasoningRuntimeContract {
    type Input;
    type Output;
    type Failure;

    /// The name of the runtime for metric collection.
    fn name(&self) -> &'static str;

    /// The core deterministic execution of the runtime.
    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure>;
}

// -----------------------------------------------------------------------------
// ANALYSIS LAYER
// -----------------------------------------------------------------------------

pub struct GoalAnalysisRuntime {
    rules_engine: Arc<RulesEngine>,
    metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl GoalAnalysisRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            metrics_emitter,
        }
    }
}

pub enum GoalAnalysisFailure {
    InvalidMission,
    NoConstraints,
}
impl ReasoningRuntimeContract for GoalAnalysisRuntime {
    type Input = CanonicalGoal;
    type Output = GoalAnalysis;
    type Failure = GoalAnalysisFailure;

    fn name(&self) -> &'static str {
        "GoalAnalysisRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let objectives = self.rules_engine.evaluate_intent(&input.intent);
        let extracted_constraints = self.rules_engine.evaluate_constraints(&input.intent);

        let mut all_constraints = input.constraints.clone();
        all_constraints.extend(extracted_constraints);

        let mut priorities = std::collections::HashMap::new();
        for (i, obj) in objectives.iter().enumerate() {
            // Basic deterministic priority assignment: order of appearance
            priorities.insert(obj.clone(), (objectives.len() - i) as f32);
        }

        let output = GoalAnalysis {
            meta: ReasoningMetadata::default(),
            decomposed_goals: objectives.clone(),
            priorities,
        };

        let id = session.generate_id(ObjectType::Artifact, "GoalAnalysis");
        session.goal_analysis_id = Some(id);

        self.metrics_emitter.emit(RuntimeMetrics {
            runtime_name: self.name().to_string(),
            duration_ms: 10,
            memory_bytes: 1024,
            cpu_usage_percent: 0.1,
            rule_count: objectives.len(),
            facts_consumed: 0,
            rules_executed: objectives.len(),
            hypotheses_produced: 0,
            alternatives_produced: 0,
            confidence: 1.0,
            decision_complexity: objectives.len(),
            replay_hash: "hash_placeholder".to_string(),
        });

        Ok(output)
    }
}

pub struct FactSelectionRuntime {
    rules_engine: Arc<RulesEngine>,
    metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl FactSelectionRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            metrics_emitter,
        }
    }
}

pub enum FactSelectionFailure {
    SnapshotNotFound,
    EmptyGraph,
}
impl ReasoningRuntimeContract for FactSelectionRuntime {
    type Input = GoalAnalysis;
    type Output = RelevantFacts;
    type Failure = FactSelectionFailure;

    fn name(&self) -> &'static str {
        "FactSelectionRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let facts = self
            .rules_engine
            .evaluate_fact_relevance(session, &input.decomposed_goals);
        let unknowns = self
            .rules_engine
            .detect_unknowns(&input.decomposed_goals, &facts);

        let output = RelevantFacts {
            meta: ReasoningMetadata::default(),
            facts: facts.clone(),
            unknowns: unknowns.clone(),
        };

        session.facts_id = Some(session.generate_id(ObjectType::Artifact, "RelevantFacts"));

        self.metrics_emitter.emit(RuntimeMetrics {
            runtime_name: self.name().to_string(),
            duration_ms: 15,
            memory_bytes: 2048,
            cpu_usage_percent: 0.2,
            rule_count: facts.len() + unknowns.len(),
            facts_consumed: facts.len(),
            rules_executed: facts.len() + unknowns.len(),
            hypotheses_produced: 0,
            alternatives_produced: 0,
            confidence: 0.9,
            decision_complexity: facts.len(),
            replay_hash: "hash_placeholder".to_string(),
        });

        Ok(output)
    }
}

pub struct HypothesisRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl HypothesisRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum HypothesisFailure {
    InsufficientFacts,
    MissingGoal,
    ConflictingConstraints,
}
impl ReasoningRuntimeContract for HypothesisRuntime {
    type Input = (RelevantFacts, GoalAnalysis);
    type Output = Vec<Hypothesis>;
    type Failure = HypothesisFailure;

    fn name(&self) -> &'static str {
        "HypothesisRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let output = self
            .rules_engine
            .generate_hypotheses(session, &input.0.facts, &input.1);
        for hyp in &output {
            session.hypotheses_ids.push(hyp.id.clone());
        }
        Ok(output)
    }
}

pub struct ContradictionRuntime {
    _rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl ContradictionRuntime {
    pub fn new(_rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            _rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum ContradictionFailure {
    UnresolvableConflict,
}
impl ReasoningRuntimeContract for ContradictionRuntime {
    type Input = Vec<Hypothesis>;
    type Output = Vec<Hypothesis>;
    type Failure = ContradictionFailure;

    fn name(&self) -> &'static str {
        "ContradictionRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        session
            .contradictions_ids
            .push(session.generate_id(ObjectType::Artifact, "Contradiction"));
        Ok(input)
    }
}

// -----------------------------------------------------------------------------
// DECISION LAYER
// -----------------------------------------------------------------------------

pub struct AlternativeRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl AlternativeRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum AlternativeFailure {
    NoValidHypotheses,
}
impl ReasoningRuntimeContract for AlternativeRuntime {
    type Input = Vec<Hypothesis>;
    type Output = Vec<Alternative>;
    type Failure = AlternativeFailure;

    fn name(&self) -> &'static str {
        "AlternativeRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let output = self
            .rules_engine
            .generate_alternatives(session, &input, &[]);
        for alt in &output {
            session.alternatives_ids.push(alt.id.clone());
        }
        Ok(output)
    }
}

pub struct DecisionRuntime {
    rules_engine: Arc<RulesEngine>,
    metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl DecisionRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            metrics_emitter,
        }
    }
}

pub enum DecisionFailure {
    AllAlternativesFailedConstraints,
}
impl ReasoningRuntimeContract for DecisionRuntime {
    type Input = Vec<Alternative>;
    type Output = Decision;
    type Failure = DecisionFailure;

    fn name(&self) -> &'static str {
        "DecisionRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let decision = self.rules_engine.evaluate_decision(session, &input, &[]);

        session.decision_matrix_id = Some(session.generate_id(ObjectType::Artifact, "Decision"));

        self.metrics_emitter.emit(RuntimeMetrics {
            runtime_name: self.name().to_string(),
            duration_ms: 18,
            memory_bytes: 2048,
            cpu_usage_percent: 0.15,
            rule_count: input.len(),
            facts_consumed: 0,
            rules_executed: decision.criteria.len(),
            hypotheses_produced: 0,
            alternatives_produced: 0,
            confidence: decision.total_weighted_score,
            decision_complexity: decision.criteria.len(),
            replay_hash: "hash_placeholder".to_string(),
        });

        Ok(decision)
    }
}

pub struct ConfidenceRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl ConfidenceRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum ConfidenceFailure {
    MissingEvidence,
}
impl ReasoningRuntimeContract for ConfidenceRuntime {
    type Input = Decision;
    type Output = ConfidenceReport;
    type Failure = ConfidenceFailure;

    fn name(&self) -> &'static str {
        "ConfidenceRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        // Use deterministic confidence evaluation
        let report = self.rules_engine.evaluate_confidence(&input);
        session.confidence_id = Some(session.generate_id(ObjectType::Artifact, "Confidence"));
        Ok(report)
    }
}

pub struct PolicyValidationRuntime {
    _rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl PolicyValidationRuntime {
    pub fn new(_rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            _rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum PolicyFailure {
    Violation(String),
}
impl ReasoningRuntimeContract for PolicyValidationRuntime {
    type Input = (Decision, ConfidenceReport);
    type Output = bool;
    type Failure = PolicyFailure;

    fn name(&self) -> &'static str {
        "PolicyValidationRuntime"
    }

    fn execute(
        &self,
        _session: &mut ReasoningSession,
        _input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        Ok(true)
    }
}

pub struct CapabilityValidationRuntime {
    _rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl CapabilityValidationRuntime {
    pub fn new(_rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            _rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum CapabilityFailure {
    MissingCapability(String),
}
impl ReasoningRuntimeContract for CapabilityValidationRuntime {
    type Input = Decision;
    type Output = bool;
    type Failure = CapabilityFailure;

    fn name(&self) -> &'static str {
        "CapabilityValidationRuntime"
    }

    fn execute(
        &self,
        _session: &mut ReasoningSession,
        _input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        Ok(true)
    }
}

pub struct StrategyRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl StrategyRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum StrategyFailure {
    InvalidDecision,
}
impl ReasoningRuntimeContract for StrategyRuntime {
    type Input = Decision;
    type Output = AbstractStrategy;
    type Failure = StrategyFailure;

    fn name(&self) -> &'static str {
        "StrategyRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        // Deterministic strategy generation
        let strategy = self.rules_engine.generate_strategy(&input);
        session.abstract_strategy_id = Some(session.generate_id(ObjectType::Artifact, "Strategy"));
        Ok(strategy)
    }
}

// -----------------------------------------------------------------------------
// REFLECTION LAYER
// -----------------------------------------------------------------------------

pub struct ReflectionRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl ReflectionRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum ReflectionFailure {
    MissingVerificationResults,
}
impl ReasoningRuntimeContract for ReflectionRuntime {
    type Input = (ConfidenceReport, Decision, AbstractStrategy);
    type Output = (ReflectionReport, LearningCandidate);
    type Failure = ReflectionFailure;

    fn name(&self) -> &'static str {
        "ReflectionRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        // Deterministic reflection evaluation
        let reflection = self
            .rules_engine
            .generate_reflection(&input.0, &input.1, &input.2);
        let candidate = LearningCandidate {
            meta: ReasoningMetadata::default(),
            reflection_id: session.generate_id(ObjectType::Memory, "LearningCandidate"),
            proposed_memory_updates: Vec::new(),
        };
        session.reflection_id = Some(session.generate_id(ObjectType::Memory, "Reflection"));
        Ok((reflection, candidate))
    }
}

pub struct ExplanationRuntime {
    rules_engine: Arc<RulesEngine>,
    _metrics_emitter: Arc<dyn MetricsEmitter>,
}

impl ExplanationRuntime {
    pub fn new(rules_engine: Arc<RulesEngine>, _metrics_emitter: Arc<dyn MetricsEmitter>) -> Self {
        Self {
            rules_engine,
            _metrics_emitter,
        }
    }
}

pub enum ExplanationFailure {
    IncompleteSessionTrace,
}
impl ReasoningRuntimeContract for ExplanationRuntime {
    type Input = ();
    type Output = ExplainabilityBundle;
    type Failure = ExplanationFailure;

    fn name(&self) -> &'static str {
        "ExplanationRuntime"
    }

    fn execute(
        &self,
        session: &mut ReasoningSession,
        _input: Self::Input,
    ) -> Result<Self::Output, Self::Failure> {
        let output = self.rules_engine.generate_explainability_bundle(session);
        session.explanation_id = Some(session.generate_id(ObjectType::Artifact, "Explanation"));
        Ok(output)
    }
}
