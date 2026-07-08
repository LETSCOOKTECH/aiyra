use crate::runtime::object::UniversalID;
use std::sync::RwLock;

#[derive(Debug, Clone)]
pub struct AdmissionRequest {
    pub execution_id: UniversalID,
    pub requested_memory: u64,
    pub requested_cpu_time: u64,
    pub priority: u8,
}

pub struct BackpressureManager {
    available_memory: RwLock<u64>,
    available_cpu_slots: RwLock<u32>,
}

impl BackpressureManager {
    pub fn new(max_memory: u64, max_cpu_slots: u32) -> Self {
        Self {
            available_memory: RwLock::new(max_memory),
            available_cpu_slots: RwLock::new(max_cpu_slots),
        }
    }

    /// 1. Admission Control & Budget Check
    pub fn admit(&self, req: &AdmissionRequest) -> Result<(), String> {
        let mem = self.available_memory.read().unwrap();
        let cpu = self.available_cpu_slots.read().unwrap();

        if req.requested_memory > *mem {
            return Err("Rejected: Insufficient memory budget".to_string());
        }

        if *cpu == 0 {
            return Err("Rejected: No CPU slots available".to_string());
        }

        Ok(())
    }

    /// 2. Reservation
    pub fn reserve(&self, req: &AdmissionRequest) -> Result<(), String> {
        self.admit(req)?;

        let mut mem = self.available_memory.write().unwrap();
        let mut cpu = self.available_cpu_slots.write().unwrap();

        // Double check after lock
        if req.requested_memory > *mem || *cpu == 0 {
            return Err("Rejected: Resources exhausted concurrently".to_string());
        }

        *mem -= req.requested_memory;
        *cpu -= 1;

        Ok(())
    }

    /// 3. Release (After Execution)
    pub fn release(&self, req: &AdmissionRequest) {
        let mut mem = self.available_memory.write().unwrap();
        let mut cpu = self.available_cpu_slots.write().unwrap();

        *mem += req.requested_memory;
        *cpu += 1;
    }
}
