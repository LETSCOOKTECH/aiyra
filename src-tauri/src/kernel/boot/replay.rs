use crate::kernel::boot::events::BootEvent;
use crate::kernel::{KernelError, KernelResult};
use crc32fast::Hasher;
use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

pub struct ReplaySimulator {
    wal_path: PathBuf,
}

impl ReplaySimulator {
    pub fn new(wal_path: PathBuf) -> Self {
        Self { wal_path }
    }

    pub async fn simulate_crash_and_replay(&self) -> KernelResult<Vec<BootEvent>> {
        let mut file = File::open(&self.wal_path).map_err(|e| {
            KernelError::SystemError(format!("Failed to open WAL for replay: {}", e))
        })?;

        let mut events = Vec::new();
        let mut len_buf = [0u8; 4];
        let mut crc_buf = [0u8; 4];

        loop {
            // Read length
            match file.read_exact(&mut len_buf) {
                Ok(_) => (),
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break, // EOF reached cleanly
                Err(e) => {
                    return Err(KernelError::SystemError(format!(
                        "WAL read error (len): {}",
                        e
                    )))
                }
            }
            let len = u32::from_le_bytes(len_buf) as usize;

            // Read CRC
            file.read_exact(&mut crc_buf)
                .map_err(|e| KernelError::SystemError(format!("WAL read error (crc): {}", e)))?;
            let expected_crc = u32::from_le_bytes(crc_buf);

            // Read data
            let mut data = vec![0u8; len];
            file.read_exact(&mut data)
                .map_err(|e| KernelError::SystemError(format!("WAL read error (data): {}", e)))?;

            // Verify CRC
            let mut hasher = Hasher::new();
            hasher.update(&data);
            let actual_crc = hasher.finalize();

            if actual_crc != expected_crc {
                return Err(KernelError::SystemError(format!(
                    "WAL corruption detected! Expected CRC {}, got {}",
                    expected_crc, actual_crc
                )));
            }

            // Deserialize event
            let event: BootEvent = serde_json::from_slice(&data).map_err(|e| {
                KernelError::SystemError(format!("WAL deserialization error: {}", e))
            })?;

            events.push(event);
        }

        Ok(events)
    }
}

impl Default for ReplaySimulator {
    fn default() -> Self {
        Self::new(PathBuf::from(std::env::temp_dir().join("aiyra_boot.wal")))
    }
}
