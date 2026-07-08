use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, Default)]
pub enum TrustLevel {
    /// Untrusted plugin, downloaded dynamically or provided by third party.
    #[default]
    Untrusted = 0,
    /// Verified third-party plugin with a valid manifest and signature.
    Verified = 1,
    /// Built-in or local-first runtime component.
    System = 2,
    /// Core Platform Kernel component (has access to all APIs).
    Kernel = 3,
}

impl TrustLevel {
    pub fn can_execute(&self, required: TrustLevel) -> bool {
        *self >= required
    }
}
