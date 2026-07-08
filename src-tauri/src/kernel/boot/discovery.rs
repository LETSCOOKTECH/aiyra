use crate::kernel::boot::manifest::BootManifest;
use crate::kernel::universal::RuntimeId;
use crate::kernel::{KernelError, KernelResult};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

pub struct RuntimeDiscovery {
    pub available_runtimes: HashMap<RuntimeId, BootManifest>,
    scan_path: PathBuf,
}

impl RuntimeDiscovery {
    pub fn new(scan_path: PathBuf) -> Self {
        Self {
            available_runtimes: HashMap::new(),
            scan_path,
        }
    }

    pub async fn scan_available_runtimes(&mut self) -> KernelResult<Vec<RuntimeId>> {
        let mut discovered = Vec::new();

        if !self.scan_path.exists() {
            // Create dir if missing
            fs::create_dir_all(&self.scan_path).map_err(|e| {
                KernelError::SystemError(format!("Failed to create runtimes directory: {}", e))
            })?;
        }

        let entries = fs::read_dir(&self.scan_path).map_err(|e| {
            KernelError::SystemError(format!("Failed to read runtimes directory: {}", e))
        })?;

        for entry in entries {
            let entry = entry.map_err(|e| {
                KernelError::SystemError(format!("Failed to read directory entry: {}", e))
            })?;

            let path = entry.path();
            if path.is_file() && path.extension().and_then(|s| s.to_str()) == Some("json") {
                let content = fs::read_to_string(&path).map_err(|e| {
                    KernelError::SystemError(format!(
                        "Failed to read manifest file {:?}: {}",
                        path, e
                    ))
                })?;

                match serde_json::from_str::<BootManifest>(&content) {
                    Ok(manifest) => {
                        let id = RuntimeId(std::borrow::Cow::Owned(manifest.runtime_id.clone()));
                        discovered.push(id.clone());
                        self.available_runtimes.insert(id, manifest);
                    }
                    Err(e) => {
                        // In production, we log this and continue, but for kernel boot, we might return an error or just warn.
                        // For now we'll just skip invalid files to prevent one bad file from halting boot,
                        // but ideally we'd log via tracing.
                        eprintln!("Warning: Failed to parse manifest {:?}: {}", path, e);
                    }
                }
            }
        }

        Ok(discovered)
    }
}

impl Default for RuntimeDiscovery {
    fn default() -> Self {
        Self::new(PathBuf::from("runtimes"))
    }
}
