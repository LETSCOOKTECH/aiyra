use crate::kernel::contract::RuntimeContract;
use crate::kernel::runtime_base::{RuntimeBase, RuntimeLifecycleState};
use crate::kernel::universal::RuntimeId;
use async_trait::async_trait;
use std::borrow::Cow;
use std::sync::Arc;
use tokio::sync::RwLock;

/// The SimulatorRuntime is a deterministic "CPU Emulator" for AIYRA.
/// It fakes external interactions (HTTP, LLM, Filesystem) and allows
/// time-travel debugging (stepping forwards and backwards through the journal).
pub struct SimulatorRuntime {
    base: RuntimeBase<SimulatorEngine>,
}

pub struct SimulatorEngine {
    current_tick: u64,
    history: Vec<SimulatorState>,
}

#[derive(Clone, Debug)]
pub struct SimulatorState {
    pub tick: u64,
    pub event: String,
}

impl SimulatorRuntime {
    pub fn new() -> Self {
        Self {
            base: RuntimeBase::new(RuntimeId(Cow::Borrowed("aiyra.simulator"))),
        }
    }

    pub async fn initialize(&mut self) -> Result<(), String> {
        let engine = SimulatorEngine {
            current_tick: 0,
            history: Vec::new(),
        };
        self.base.install(engine);
        self.base
            .transition(RuntimeLifecycleState::Initialized)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    pub async fn start(&mut self) -> Result<(), String> {
        if self.base.is_ready() {
            self.base
                .transition(RuntimeLifecycleState::Running)
                .map_err(|e| e.to_string())?;
            Ok(())
        } else {
            Err("Cannot start, not initialized".to_string())
        }
    }

    pub async fn stop(&mut self) -> Result<(), String> {
        let _ = self.base.transition(RuntimeLifecycleState::Stopping);
        self.base
            .transition(RuntimeLifecycleState::Stopped)
            .map_err(|e| e.to_string())?;
        Ok(())
    }

    /// Step the simulator forward by one deterministic tick.
    pub async fn step_forward(&mut self) -> Result<(), String> {
        let engine = self.base.engine_mut().map_err(|e| e.to_string())?;
        engine.current_tick += 1;
        engine.history.push(SimulatorState {
            tick: engine.current_tick,
            event: format!("Tick {}", engine.current_tick),
        });
        Ok(())
    }

    /// Step the simulator backward by one tick (Time Travel).
    pub async fn step_backward(&mut self) -> Result<(), String> {
        let engine = self.base.engine_mut().map_err(|e| e.to_string())?;
        if engine.current_tick > 0 {
            engine.current_tick -= 1;
            engine.history.pop();
        }
        Ok(())
    }

    pub fn id(&self) -> RuntimeId {
        self.base.id.clone()
    }

    pub fn contract(&self) -> RuntimeContract {
        RuntimeContract::empty("aiyra.simulator")
    }
}
