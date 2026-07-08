use crate::runtime::security::token::{CapabilityToken, SecurityToken};
use std::path::Path;

pub struct Sandbox;

impl Sandbox {
    /// Validates if an operation is allowed under the current capability token
    pub fn validate_file_access(token: &CapabilityToken, path: &Path) -> Result<(), anyhow::Error> {
        if token.is_expired() {
            return Err(anyhow::anyhow!("Capability token expired"));
        }

        let canonical_requested = std::fs::canonicalize(path)
            .map_err(|e| anyhow::anyhow!("Failed to canonicalize requested path: {}", e))?;

        let req_str = canonical_requested.to_str().unwrap_or("");

        for allowed in &token.fs_access_paths {
            if let Ok(canonical_allowed) = std::fs::canonicalize(Path::new(allowed)) {
                if let Some(allowed_str) = canonical_allowed.to_str() {
                    if req_str.starts_with(allowed_str) {
                        return Ok(());
                    }
                }
            }
        }

        Err(anyhow::anyhow!(
            "Access denied: Path not explicitly allowed in token (Canonical: {})",
            req_str
        ))
    }

    pub fn validate_network_access(token: &CapabilityToken) -> Result<(), anyhow::Error> {
        if token.is_expired() {
            return Err(anyhow::anyhow!("Capability token expired"));
        }

        if !token.network_access {
            return Err(anyhow::anyhow!(
                "Access denied: Network access forbidden by token"
            ));
        }

        Ok(())
    }
}
