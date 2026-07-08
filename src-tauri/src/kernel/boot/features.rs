use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Hash)]
pub enum FeatureGate {
    FastBoot,
    RecoveryReplay,
    StrictCapabilities,
    TelemetryExport,
    ExperimentalScheduler,
}

#[derive(Debug, Clone, Default)]
pub struct FeatureConfig {
    enabled: HashSet<FeatureGate>,
}

impl FeatureConfig {
    pub fn new() -> Self {
        Self {
            enabled: HashSet::new(),
        }
    }

    pub fn enable(&mut self, feature: FeatureGate) {
        self.enabled.insert(feature);
    }

    pub fn is_enabled(&self, feature: &FeatureGate) -> bool {
        self.enabled.contains(feature)
    }
}
