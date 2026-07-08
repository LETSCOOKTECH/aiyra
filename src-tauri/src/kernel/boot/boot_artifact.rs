use crate::kernel::boot::certificate_chain::SystemCertificate;
use crate::kernel::KernelError;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Write;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BootArtifact {
    pub boot_id: String,
    pub timestamps_ms: Vec<u64>,
    pub critical_path: Vec<String>,
    pub runtime_graph: String,
    pub metrics: String,
    pub certificate: SystemCertificate,
    pub warnings: Vec<String>,
    pub journal_checksum: u32,
    pub hash: String,
    pub performance_ms: u64,
    pub version: String,
    pub crash_reason: Option<String>,
    pub environment: String,
}

pub struct BootArtifactGenerator;

impl BootArtifactGenerator {
    pub fn new() -> Self {
        Self
    }

    pub async fn generate_and_save(
        &self,
        artifact: &BootArtifact,
        path: &str,
    ) -> Result<(), KernelError> {
        let serialized = serde_json::to_string_pretty(artifact).map_err(|e| {
            KernelError::SystemError(format!("Artifact serialization failed: {}", e))
        })?;

        let mut file = File::create(path).map_err(|e| {
            KernelError::SystemError(format!("Failed to create artifact file: {}", e))
        })?;

        file.write_all(serialized.as_bytes()).map_err(|e| {
            KernelError::SystemError(format!("Failed to write artifact file: {}", e))
        })?;

        Ok(())
    }
}
