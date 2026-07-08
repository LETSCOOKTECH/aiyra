use crate::intelligence::reasoning::metrics::{MetricsEmitter, TelemetryMetricsEmitter};
use crate::intelligence::reasoning::models::*;
use crate::intelligence::reasoning::repository::ReasoningRepository;
use crate::intelligence::reasoning::rules::RulesEngine;
use crate::intelligence::reasoning::runtimes::*;
use crate::intelligence::reasoning::session::{ReasoningPolicy, ReasoningSession};
use crate::runtime::object::id::UniversalID;
use std::sync::Arc;

/// The central execution orchestrator for the Reasoning layer.
/// This connects the individual Runtimes into a deterministic pipeline.
pub struct ReasoningPipeline {
    _repository: Arc<ReasoningRepository>,
    goal_runtime: GoalAnalysisRuntime,
    fact_runtime: FactSelectionRuntime,
    hypothesis_runtime: HypothesisRuntime,
    contradiction_runtime: ContradictionRuntime,
    alternative_runtime: AlternativeRuntime,
    decision_runtime: DecisionRuntime,
    confidence_runtime: ConfidenceRuntime,
    policy_runtime: PolicyValidationRuntime,
    capability_runtime: CapabilityValidationRuntime,
    strategy_runtime: StrategyRuntime,
    reflection_runtime: ReflectionRuntime,
    explanation_runtime: ExplanationRuntime,
}

impl ReasoningPipeline {
    pub fn new(repository: Arc<ReasoningRepository>) -> Self {
        let rules_engine = Arc::new(RulesEngine::new());
        let metrics_emitter: Arc<dyn MetricsEmitter> = Arc::new(TelemetryMetricsEmitter::new());

        Self {
            _repository: repository,
            goal_runtime: GoalAnalysisRuntime::new(rules_engine.clone(), metrics_emitter.clone()),
            fact_runtime: FactSelectionRuntime::new(rules_engine.clone(), metrics_emitter.clone()),
            hypothesis_runtime: HypothesisRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            contradiction_runtime: ContradictionRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            alternative_runtime: AlternativeRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            decision_runtime: DecisionRuntime::new(rules_engine.clone(), metrics_emitter.clone()),
            confidence_runtime: ConfidenceRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            policy_runtime: PolicyValidationRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            capability_runtime: CapabilityValidationRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            strategy_runtime: StrategyRuntime::new(rules_engine.clone(), metrics_emitter.clone()),
            reflection_runtime: ReflectionRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
            explanation_runtime: ExplanationRuntime::new(
                rules_engine.clone(),
                metrics_emitter.clone(),
            ),
        }
    }

    /// Executes the full reasoning lifecycle for a given mission and knowledge snapshot.
    pub fn execute_mission(
        &self,
        mission_id: UniversalID,
        intent: String,
        snapshot_id: UniversalID,
        logical_timestamp: u64,
    ) -> Result<AbstractStrategy, String> {
        // Initialize the Replay Boundary Container
        let mut session = ReasoningSession::new(
            mission_id.clone(),
            snapshot_id.clone(),
            ReasoningPolicy::Balanced, // Default for now
            logical_timestamp,
        );

        let canonical_goal = CanonicalGoal {
            intent,
            constraints: Vec::new(),
        };

        // ANALYSIS LAYER
        let goal_analysis = self
            .goal_runtime
            .execute(&mut session, canonical_goal)
            .map_err(|_| "GoalAnalysis failed".to_string())?;

        let relevant_facts = self
            .fact_runtime
            .execute(&mut session, goal_analysis.clone())
            .map_err(|_| "FactSelection failed".to_string())?;

        let hypotheses = self
            .hypothesis_runtime
            .execute(&mut session, (relevant_facts, goal_analysis))
            .map_err(|_| "HypothesisGeneration failed".to_string())?;

        let resolved_hypotheses = self
            .contradiction_runtime
            .execute(&mut session, hypotheses)
            .map_err(|_| "ContradictionResolution failed".to_string())?;

        // DECISION LAYER
        let alternatives = self
            .alternative_runtime
            .execute(&mut session, resolved_hypotheses)
            .map_err(|_| "AlternativeGeneration failed".to_string())?;

        let decision = self
            .decision_runtime
            .execute(&mut session, alternatives)
            .map_err(|_| "Decision failed".to_string())?;

        let confidence = self
            .confidence_runtime
            .execute(&mut session, decision.clone())
            .map_err(|_| "ConfidenceCalculation failed".to_string())?;

        let policy_ok = self
            .policy_runtime
            .execute(&mut session, (decision.clone(), confidence.clone()))
            .map_err(|_| "PolicyValidation failed".to_string())?;

        if !policy_ok {
            return Err("Policy Violation".to_string());
        }

        let capabilities_ok = self
            .capability_runtime
            .execute(&mut session, decision.clone())
            .map_err(|_| "CapabilityValidation failed".to_string())?;

        if !capabilities_ok {
            return Err("Capability Missing".to_string());
        }

        let abstract_strategy = self
            .strategy_runtime
            .execute(&mut session, decision.clone())
            .map_err(|_| "StrategyGeneration failed".to_string())?;

        // REFLECTION LAYER
        // In a real flow, reflection runs *after* execution.
        // We include it here in the pipeline test for structural completeness.
        let (_reflection, _learning_candidate) = self
            .reflection_runtime
            .execute(
                &mut session,
                (
                    confidence.clone(),
                    decision.clone(),
                    abstract_strategy.clone(),
                ),
            )
            .map_err(|_| "Reflection failed".to_string())?;

        let _explanation = self
            .explanation_runtime
            .execute(&mut session, ())
            .map_err(|_| "Explanation failed".to_string())?;

        // Mark session complete
        session.completed = true;

        // Ensure everything is journaled securely via the ReasoningRepository
        // (Pseudocode, realistically we would wrap these models in UniversalObjects)
        // self.repository.register_reasoning_artifact(...);

        Ok(abstract_strategy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::object::id::ObjectType;
    use crate::runtime::object::runtime::ObjectService;

    #[tokio::test]
    async fn test_full_reasoning_pipeline() {
        let storage = crate::runtime::storage::StorageService::new_test().await;
        let data_platform = crate::kernel::data_platform::DataPlatform::new(storage);
        let handle = data_platform.state_handle();
        handle.initialize().await.unwrap();

        let object_service = Arc::new(ObjectService::new(handle));
        let repository = Arc::new(ReasoningRepository::new(object_service));
        let pipeline = ReasoningPipeline::new(repository);

        let mission_id = UniversalID::new(ObjectType::Mission);
        let snapshot_id = UniversalID::new(ObjectType::Artifact);

        let logical_timestamp = 1000; // Mock logical clock for deterministic testing

        let result = pipeline.execute_mission(
            mission_id.clone(),
            "Certify repository for circular dependencies".to_string(),
            snapshot_id.clone(),
            logical_timestamp,
        );

        assert!(result.is_ok(), "Pipeline should complete successfully");
    }

    #[tokio::test]
    async fn test_pipeline_determinism() {
        let storage = crate::runtime::storage::StorageService::new_test().await;
        let data_platform = crate::kernel::data_platform::DataPlatform::new(storage);
        let handle = data_platform.state_handle();
        handle.initialize().await.unwrap();

        let object_service = Arc::new(ObjectService::new(handle));
        let repository = Arc::new(ReasoningRepository::new(object_service));
        let pipeline = ReasoningPipeline::new(repository);

        let mission_id = UniversalID::new(ObjectType::Mission);
        let snapshot_id = UniversalID::new(ObjectType::Artifact);
        let logical_timestamp = 1000;

        let result1 = pipeline
            .execute_mission(
                mission_id.clone(),
                "Optimize memory usage".to_string(),
                snapshot_id.clone(),
                logical_timestamp,
            )
            .unwrap();

        let result2 = pipeline
            .execute_mission(
                mission_id.clone(),
                "Optimize memory usage".to_string(),
                snapshot_id.clone(),
                logical_timestamp,
            )
            .unwrap();

        assert_eq!(
            result1, result2,
            "Pipeline must produce identical strategy outputs for identical inputs"
        );
    }
}
