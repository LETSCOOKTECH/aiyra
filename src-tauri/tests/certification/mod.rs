// Certification Framework Mod
pub mod architecture;
#[path = "behavior/mod.rs"]
pub mod behavior;
pub mod performance;
pub mod reliability;
pub mod security;

use std::sync::Mutex;
pub static TEST_MUTEX: Mutex<()> = Mutex::new(());
