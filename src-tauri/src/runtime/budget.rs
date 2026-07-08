use std::sync::Arc;
use tokio::sync::RwLock;
// use crate::runtime::error::AiyraError;

#[derive(Debug, Clone)]
pub struct BudgetState {
    pub tokens_used: u64,
    pub current_cost: f64,
    pub daily_limit: f64,
    pub is_exhausted: bool,
}

#[derive(Clone)]
pub struct BudgetManager {
    state: Arc<RwLock<BudgetState>>,
}

impl BudgetManager {
    pub fn new(daily_limit: f64) -> Self {
        Self {
            state: Arc::new(RwLock::new(BudgetState {
                tokens_used: 0,
                current_cost: 0.0,
                daily_limit,
                is_exhausted: false,
            })),
        }
    }

    pub async fn add_cost(&self, cost: f64, tokens: u64) {
        let mut state = self.state.write().await;
        state.current_cost += cost;
        state.tokens_used += tokens;
        if state.current_cost >= state.daily_limit {
            state.is_exhausted = true;
        }
    }

    pub async fn is_exhausted(&self) -> bool {
        self.state.read().await.is_exhausted
    }
}
