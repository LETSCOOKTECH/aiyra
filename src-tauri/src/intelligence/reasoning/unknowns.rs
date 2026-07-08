use crate::intelligence::reasoning::models::Unknown;

pub struct UnknownManager {
    unknowns: std::sync::RwLock<Vec<Unknown>>,
}

impl Default for UnknownManager {
    fn default() -> Self {
        Self::new()
    }
}

impl UnknownManager {
    pub fn new() -> Self {
        Self {
            unknowns: std::sync::RwLock::new(Vec::new()),
        }
    }

    pub fn register_unknown(&self, unknown: Unknown) {
        let mut w = self.unknowns.write().unwrap();
        w.push(unknown);
    }

    pub fn get_all_unknowns(&self) -> Vec<Unknown> {
        let r = self.unknowns.read().unwrap();
        r.clone()
    }
}
