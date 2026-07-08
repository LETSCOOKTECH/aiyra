use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompatibilityLevel {
    Full,
    MigrationRequired,
    Incompatible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityMatrix {
    pub journal_version: u32,
    pub state_version: u32,
    pub reducer_version: u32,
    pub checkpoint_version: u32,
    pub abi_version: u32,
}

impl CompatibilityMatrix {
    pub fn new() -> Self {
        Self {
            journal_version: 1,
            state_version: 1,
            reducer_version: 1,
            checkpoint_version: 1,
            abi_version: 1,
        }
    }

    /// Verifies if a historical state can be replayed safely with the current kernel versions
    pub fn verify_historical_compatibility(&self, historical: &CompatibilityMatrix) -> CompatibilityLevel {
        if self.abi_version < historical.abi_version {
            return CompatibilityLevel::Incompatible; // Cannot process future ABIs
        }

        if self.journal_version != historical.journal_version {
            // Suppose version 2 requires a migration of version 1 events
            return CompatibilityLevel::MigrationRequired;
        }

        CompatibilityLevel::Full
    }
}

/// Abstract representation of an OS signal
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsSignal {
    Interrupt,
    Terminate,
    Quit,
    User1,
    User2,
}

/// GPU API Types
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuBackend {
    Vulkan,
    Metal,
    Dx12,
    Cuda,
    OpenCl,
    None,
}

/// OS limits abstraction
#[derive(Debug, Clone, Default)]
pub struct OsLimits {
    pub max_open_files: Option<u64>,
    pub max_memory_bytes: Option<u64>,
}

// -----------------------------------------------------------------------------
// OS Boundary Abstractions (Traits)
// -----------------------------------------------------------------------------

/// Mockable interface for OS-level paths
#[async_trait::async_trait]
pub trait PlatformPaths: Send + Sync {
    fn home_dir(&self) -> Option<PathBuf>;
    fn config_dir(&self) -> Option<PathBuf>;
    fn data_dir(&self) -> Option<PathBuf>;
    fn temp_dir(&self) -> PathBuf;
}

/// Mockable interface for Environment Variables
#[async_trait::async_trait]
pub trait PlatformEnv: Send + Sync {
    fn get_var(&self, key: &str) -> Option<String>;
    fn set_var(&self, key: &str, value: &str);
    fn remove_var(&self, key: &str);
    fn all_vars(&self) -> HashMap<String, String>;
}

/// Mockable interface for OS signals
#[async_trait::async_trait]
pub trait PlatformSignals: Send + Sync {
    /// Wait for the next OS signal. Returns None if signals cannot be caught.
    async fn wait_for_signal(&self) -> Option<OsSignal>;
}

/// Mockable interface for Native Limits (e.g. file descriptors)
#[async_trait::async_trait]
pub trait PlatformLimits: Send + Sync {
    /// Get the OS limits
    fn get_limits(&self) -> OsLimits;
    /// Attempt to set the soft file descriptor limit
    fn set_file_descriptor_limit(&self, limit: u64) -> Result<(), String>;
}

/// Mockable interface for GPU abstractions
#[async_trait::async_trait]
pub trait PlatformGpu: Send + Sync {
    fn get_primary_backend(&self) -> GpuBackend;
    fn get_available_memory(&self) -> Option<u64>;
    fn get_device_name(&self) -> Option<String>;
}

/// A combined interface encapsulating all platform-specific boundaries.
pub trait PlatformCompatibility: Send + Sync {
    fn paths(&self) -> &dyn PlatformPaths;
    fn env(&self) -> &dyn PlatformEnv;
    fn signals(&self) -> &dyn PlatformSignals;
    fn limits(&self) -> &dyn PlatformLimits;
    fn gpu(&self) -> &dyn PlatformGpu;
}

// -----------------------------------------------------------------------------
// Native Implementations
// -----------------------------------------------------------------------------

pub struct NativePlatformPaths;
#[async_trait::async_trait]
impl PlatformPaths for NativePlatformPaths {
    fn home_dir(&self) -> Option<PathBuf> {
        directories::UserDirs::new().map(|d| d.home_dir().to_path_buf())
    }
    fn config_dir(&self) -> Option<PathBuf> {
        directories::ProjectDirs::from("com", "aiyra", "aiyra-core")
            .map(|d| d.config_dir().to_path_buf())
    }
    fn data_dir(&self) -> Option<PathBuf> {
        directories::ProjectDirs::from("com", "aiyra", "aiyra-core")
            .map(|d| d.data_dir().to_path_buf())
    }
    fn temp_dir(&self) -> PathBuf {
        std::env::temp_dir()
    }
}

pub struct NativePlatformEnv;
#[async_trait::async_trait]
impl PlatformEnv for NativePlatformEnv {
    fn get_var(&self, key: &str) -> Option<String> {
        std::env::var(key).ok()
    }
    fn set_var(&self, key: &str, value: &str) {
        std::env::set_var(key, value);
    }
    fn remove_var(&self, key: &str) {
        std::env::remove_var(key);
    }
    fn all_vars(&self) -> HashMap<String, String> {
        std::env::vars().collect()
    }
}

pub struct NativePlatformSignals;
#[async_trait::async_trait]
impl PlatformSignals for NativePlatformSignals {
    #[cfg(unix)]
    async fn wait_for_signal(&self) -> Option<OsSignal> {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigint = signal(SignalKind::interrupt()).ok()?;
        let mut sigterm = signal(SignalKind::terminate()).ok()?;
        let mut sigquit = signal(SignalKind::quit()).ok()?;
        
        tokio::select! {
            _ = sigint.recv() => Some(OsSignal::Interrupt),
            _ = sigterm.recv() => Some(OsSignal::Terminate),
            _ = sigquit.recv() => Some(OsSignal::Quit),
        }
    }
    
    #[cfg(windows)]
    async fn wait_for_signal(&self) -> Option<OsSignal> {
        if let Ok(()) = tokio::signal::ctrl_c().await {
            Some(OsSignal::Interrupt)
        } else {
            None
        }
    }

    #[cfg(not(any(unix, windows)))]
    async fn wait_for_signal(&self) -> Option<OsSignal> {
        None
    }
}

pub struct NativePlatformLimits;
#[async_trait::async_trait]
impl PlatformLimits for NativePlatformLimits {
    #[cfg(unix)]
    fn get_limits(&self) -> OsLimits {
        OsLimits {
            max_open_files: None, // In real code, one would use libc::rlimit or rlimit crate
            max_memory_bytes: None,
        }
    }
    
    #[cfg(not(unix))]
    fn get_limits(&self) -> OsLimits {
        OsLimits::default()
    }

    #[cfg(unix)]
    fn set_file_descriptor_limit(&self, _limit: u64) -> Result<(), String> {
        // Need a C crate like libc or rlimit to set this properly
        Err("Not implemented natively yet".into())
    }
    
    #[cfg(windows)]
    fn set_file_descriptor_limit(&self, _limit: u64) -> Result<(), String> {
        Err("Windows does not use file descriptor limits in the same way".into())
    }
    
    #[cfg(not(any(unix, windows)))]
    fn set_file_descriptor_limit(&self, _limit: u64) -> Result<(), String> {
        Err("Unsupported OS".into())
    }
}

pub struct NativePlatformGpu;
#[async_trait::async_trait]
impl PlatformGpu for NativePlatformGpu {
    fn get_primary_backend(&self) -> GpuBackend {
        #[cfg(target_os = "windows")]
        return GpuBackend::Dx12;
        #[cfg(target_os = "macos")]
        return GpuBackend::Metal;
        #[cfg(all(unix, not(target_os = "macos")))]
        return GpuBackend::Vulkan;
        #[cfg(not(any(target_os = "windows", target_os = "macos", unix)))]
        return GpuBackend::None;
    }

    fn get_available_memory(&self) -> Option<u64> {
        None
    }

    fn get_device_name(&self) -> Option<String> {
        None
    }
}

pub struct NativeCompatibilityLayer {
    paths: NativePlatformPaths,
    env: NativePlatformEnv,
    signals: NativePlatformSignals,
    limits: NativePlatformLimits,
    gpu: NativePlatformGpu,
}

impl NativeCompatibilityLayer {
    pub fn new() -> Self {
        Self {
            paths: NativePlatformPaths,
            env: NativePlatformEnv,
            signals: NativePlatformSignals,
            limits: NativePlatformLimits,
            gpu: NativePlatformGpu,
        }
    }
}

impl Default for NativeCompatibilityLayer {
    fn default() -> Self {
        Self::new()
    }
}

impl PlatformCompatibility for NativeCompatibilityLayer {
    fn paths(&self) -> &dyn PlatformPaths {
        &self.paths
    }
    fn env(&self) -> &dyn PlatformEnv {
        &self.env
    }
    fn signals(&self) -> &dyn PlatformSignals {
        &self.signals
    }
    fn limits(&self) -> &dyn PlatformLimits {
        &self.limits
    }
    fn gpu(&self) -> &dyn PlatformGpu {
        &self.gpu
    }
}
