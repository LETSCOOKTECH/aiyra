use crate::kernel::universal::RuntimeId;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct FeatureFlag {
    pub name: String,
    pub enabled: bool,
    pub version_introduced: String,
}

#[derive(Debug, Clone)]
pub struct Capability {
    pub name: String,
    pub required_by: Vec<RuntimeId>,
    pub provided_by: Option<RuntimeId>,
}

pub struct Negotiator {
    pub features: HashMap<String, FeatureFlag>,
    pub capabilities: HashMap<String, Capability>,
}

impl Default for Negotiator {
    fn default() -> Self {
        Self::new()
    }
}

impl Negotiator {
    pub fn new() -> Self {
        Self {
            features: HashMap::new(),
            capabilities: HashMap::new(),
        }
    }

    pub fn register_capability(&mut self, name: &str, provider: RuntimeId) {
        let cap = self
            .capabilities
            .entry(name.to_string())
            .or_insert_with(|| Capability {
                name: name.to_string(),
                required_by: Vec::new(),
                provided_by: None,
            });
        cap.provided_by = Some(provider);
    }

    pub fn require_capability(&mut self, name: &str, consumer: RuntimeId) {
        let cap = self
            .capabilities
            .entry(name.to_string())
            .or_insert_with(|| Capability {
                name: name.to_string(),
                required_by: Vec::new(),
                provided_by: None,
            });
        cap.required_by.push(consumer);
    }

    pub fn check_satisfaction(&self) -> Result<(), String> {
        for (name, cap) in &self.capabilities {
            if !cap.required_by.is_empty() && cap.provided_by.is_none() {
                return Err(format!(
                    "Capability '{}' is required but not provided by any UniversalRuntime.",
                    name
                ));
            }
        }
        Ok(())
    }
}
