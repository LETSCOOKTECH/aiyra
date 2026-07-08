use crate::kernel::boot::events::BootEvent;
use crate::kernel::KernelError;
use crc32fast::Hasher;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub struct BootJournal {
    wal_file: File,
    #[allow(dead_code)]
    path: PathBuf,
    cursor: u64,
}

impl BootJournal {
    /// Opens the WAL file and recovers any valid events, truncating corrupted tails.
    pub fn open_and_recover<P: AsRef<Path>>(
        path: P,
    ) -> Result<(Self, Vec<BootEvent>), KernelError> {
        let path_buf = path.as_ref().to_path_buf();
        let mut wal_file = OpenOptions::new()
            .create(true)
            .append(true)
            .read(true)
            .open(&path_buf)
            .map_err(|e| KernelError::SystemError(format!("Failed to open WAL: {}", e)))?;

        wal_file
            .seek(SeekFrom::Start(0))
            .map_err(|e| KernelError::SystemError(e.to_string()))?;

        let mut events = Vec::new();
        let mut valid_cursor = 0u64;

        loop {
            let mut len_buf = [0u8; 4];
            match wal_file.read_exact(&mut len_buf) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(e) => return Err(KernelError::SystemError(format!("WAL read error: {}", e))),
            }

            let len = u32::from_le_bytes(len_buf) as usize;

            let mut crc_buf = [0u8; 4];
            if wal_file.read_exact(&mut crc_buf).is_err() {
                break; // Corrupted tail
            }
            let expected_crc = u32::from_le_bytes(crc_buf);

            let mut data = vec![0u8; len];
            if wal_file.read_exact(&mut data).is_err() {
                break; // Corrupted tail
            }

            let mut hasher = Hasher::new();
            hasher.update(&data);
            let actual_crc = hasher.finalize();

            if actual_crc != expected_crc {
                // CRC mismatch implies corruption from this point forward
                break;
            }

            match serde_json::from_slice::<BootEvent>(&data) {
                Ok(event) => {
                    events.push(event);
                    valid_cursor += 4 + 4 + len as u64; // len + crc + data
                }
                Err(_) => {
                    // Invalid JSON payload, considered corruption
                    break;
                }
            }
        }

        // Truncate file to valid cursor to discard any corrupted tails
        wal_file
            .set_len(valid_cursor)
            .map_err(|e| KernelError::SystemError(format!("Failed to truncate WAL: {}", e)))?;
        // Move file pointer to end for appending
        wal_file
            .seek(SeekFrom::End(0))
            .map_err(|e| KernelError::SystemError(e.to_string()))?;

        Ok((
            Self {
                wal_file,
                path: path_buf,
                cursor: valid_cursor,
            },
            events,
        ))
    }

    pub fn append_event(&mut self, event: &BootEvent) -> Result<(), KernelError> {
        let data = serde_json::to_vec(event)
            .map_err(|e| KernelError::SystemError(format!("Serialization error: {}", e)))?;

        let mut hasher = Hasher::new();
        hasher.update(&data);
        let crc = hasher.finalize();

        self.wal_file
            .write_all(&(data.len() as u32).to_le_bytes())
            .map_err(|e| KernelError::SystemError(e.to_string()))?;
        self.wal_file
            .write_all(&crc.to_le_bytes())
            .map_err(|e| KernelError::SystemError(e.to_string()))?;
        self.wal_file
            .write_all(&data)
            .map_err(|e| KernelError::SystemError(e.to_string()))?;

        self.wal_file
            .sync_data()
            .map_err(|e| KernelError::SystemError(e.to_string()))?;

        self.cursor += 4 + 4 + data.len() as u64;

        Ok(())
    }
}
