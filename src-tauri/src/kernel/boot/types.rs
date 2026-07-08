use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BootReason {
    ColdStart,
    WarmRestart,
    CrashRecovery,
    UpdateRollout,
    ManualOverride,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BootMode {
    Production,
    SafeMode,
    Diagnostic,
    Recovery,
}
