use crate::intelligence::shared::runtime::ProviderAdapter;
use async_trait::async_trait;
use serde_json::Value;

pub struct MockLlmAdapter {
    pub deterministic_response: Value,
}

impl MockLlmAdapter {
    pub fn new(deterministic_response: Value) -> Self {
        Self {
            deterministic_response,
        }
    }
}

#[async_trait]
impl ProviderAdapter for MockLlmAdapter {
    async fn invoke(&self, _request: Value) -> Result<Value, anyhow::Error> {
        // Return exactly what the test configured it to return
        Ok(self.deterministic_response.clone())
    }
}
