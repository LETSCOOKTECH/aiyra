use crate::kernel::boot::manifest::BootManifest;
use crate::kernel::KernelError;

pub struct SystemResources {
    pub total_cpu_cores: f32,
    pub total_memory_mb: u64,
    pub total_threads: u32,
    pub total_fds: u32,
}

pub struct BootBudgetEnforcer {
    available: SystemResources,
}

impl BootBudgetEnforcer {
    pub fn new() -> Self {
        use sysinfo::System;
        let mut sys = System::new_all();
        sys.refresh_all();

        Self {
            available: SystemResources {
                total_cpu_cores: sys.cpus().len() as f32,
                total_memory_mb: sys.total_memory() / 1024 / 1024,
                total_threads: 10_000, // Safe default max threads
                total_fds: 65535,
            },
        }
    }

    pub async fn reserve_budget(&mut self, manifest: &BootManifest) -> Result<(), KernelError> {
        let req = &manifest.resource_budget;

        if self.available.total_cpu_cores < req.cpu_cores {
            return Err(KernelError::SystemError(format!(
                "CPU budget exceeded for {}",
                manifest.runtime_id
            )));
        }
        if self.available.total_memory_mb < req.memory_mb {
            return Err(KernelError::SystemError(format!(
                "Memory budget exceeded for {}",
                manifest.runtime_id
            )));
        }
        if self.available.total_threads < req.threads {
            return Err(KernelError::SystemError(format!(
                "Thread budget exceeded for {}",
                manifest.runtime_id
            )));
        }
        if self.available.total_fds < req.file_descriptors {
            return Err(KernelError::SystemError(format!(
                "File Descriptor budget exceeded for {}",
                manifest.runtime_id
            )));
        }

        self.available.total_cpu_cores -= req.cpu_cores;
        self.available.total_memory_mb -= req.memory_mb;
        self.available.total_threads -= req.threads;
        self.available.total_fds -= req.file_descriptors;

        Ok(())
    }
}
