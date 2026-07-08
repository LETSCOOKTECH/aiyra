use crate::security::tokens::CapabilityToken;
use crate::security::trust::TrustLevel;

#[derive(Debug)]
pub enum SandboxError {
    UntrustedExecution,
    MissingCapability(String),
    ExpiredToken,
    InvalidSignature,
}

/// A Sandbox restricts execution to the given token and trust level.
pub struct ExecutionSandbox {
    pub active_token: Option<CapabilityToken>,
    pub trust_level: TrustLevel,
}

impl ExecutionSandbox {
    pub fn new(trust_level: TrustLevel) -> Self {
        Self {
            active_token: None,
            trust_level,
        }
    }

    pub fn with_token(mut self, token: CapabilityToken) -> Self {
        self.active_token = Some(token);
        self
    }

    pub fn enforce_capability(&self, required_cap: &str) -> Result<(), SandboxError> {
        // Kernel level skips all capability checks
        if self.trust_level == TrustLevel::Kernel {
            return Ok(());
        }

        if let Some(token) = &self.active_token {
            if !token.is_valid() {
                return Err(SandboxError::InvalidSignature);
            }
            if !token.has_capability(required_cap) {
                return Err(SandboxError::MissingCapability(required_cap.to_string()));
            }
            Ok(())
        } else {
            Err(SandboxError::MissingCapability(required_cap.to_string()))
        }
    }
}
