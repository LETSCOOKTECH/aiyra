use crate::kernel::KernelError;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;

pub struct BootIntegrityChecker;

impl BootIntegrityChecker {
    pub fn new() -> Self {
        Self
    }

    pub fn verify_file_hash(&self, path: &str, expected_hash: &str) -> Result<(), KernelError> {
        let mut file = File::open(path)
            .map_err(|e| KernelError::SecurityError(format!("Failed to open {}: {}", path, e)))?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];

        loop {
            let n = file
                .read(&mut buffer)
                .map_err(|e| KernelError::SecurityError(format!("Read error: {}", e)))?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }

        let result = hasher.finalize();
        let hash = result
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();
        if hash != expected_hash {
            return Err(KernelError::SecurityError(format!(
                "Integrity violation for {}: expected {}, got {}",
                path, expected_hash, hash
            )));
        }
        Ok(())
    }
}
