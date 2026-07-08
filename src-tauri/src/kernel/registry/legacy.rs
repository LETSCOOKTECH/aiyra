use crate::kernel::universal::{RuntimeId, UniversalRuntime};
use crate::security::manifest::RuntimeManifest;
use crate::security::sandbox::ExecutionSandbox;
use std::collections::HashMap;

/// A formal directory entry for a registered runtime.
pub struct RuntimeDirectoryEntry {
    pub manifest: RuntimeManifest,
    pub sandbox: ExecutionSandbox,
    pub runtime: Box<dyn UniversalRuntime>,
}

/// The V2 Runtime Registry that tracks capabilities and isolated sandboxes.
pub struct LegacyRuntimeRegistry {
    entries: HashMap<RuntimeId, RuntimeDirectoryEntry>,
}

impl Default for LegacyRuntimeRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl LegacyRuntimeRegistry {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn register(&mut self, manifest: RuntimeManifest, runtime: Box<dyn UniversalRuntime>) {
        let id = runtime.id();
        let sandbox = ExecutionSandbox::new(manifest.trust_level);
        let entry = RuntimeDirectoryEntry {
            manifest,
            sandbox,
            runtime,
        };
        self.entries.insert(id, entry);
    }

    #[allow(clippy::borrowed_box)]
    pub fn get_runtime(&self, id: &RuntimeId) -> Option<&Box<dyn UniversalRuntime>> {
        self.entries.get(id).map(|e| &e.runtime)
    }

    #[allow(clippy::borrowed_box)]
    pub fn get_runtime_mut(&mut self, id: &RuntimeId) -> Option<&mut Box<dyn UniversalRuntime>> {
        self.entries.get_mut(id).map(|e| &mut e.runtime)
    }

    pub fn get_entry(&self, id: &RuntimeId) -> Option<&RuntimeDirectoryEntry> {
        self.entries.get(id)
    }

    pub fn get_entry_mut(&mut self, id: &RuntimeId) -> Option<&mut RuntimeDirectoryEntry> {
        self.entries.get_mut(id)
    }

    pub fn get_manifest(&self, id: &RuntimeId) -> Option<&RuntimeManifest> {
        self.entries.get(id).map(|e| &e.manifest)
    }

    pub fn get_sandbox(&self, id: &RuntimeId) -> Option<&ExecutionSandbox> {
        self.entries.get(id).map(|e| &e.sandbox)
    }

    pub fn iter_runtimes(&self) -> impl Iterator<Item = (&RuntimeId, &Box<dyn UniversalRuntime>)> {
        self.entries.iter().map(|(id, entry)| (id, &entry.runtime))
    }

    pub fn iter_runtimes_mut(
        &mut self,
    ) -> impl Iterator<Item = (&RuntimeId, &mut Box<dyn UniversalRuntime>)> {
        self.entries
            .iter_mut()
            .map(|(id, entry)| (id, &mut entry.runtime))
    }

    pub fn iter_entries(&self) -> impl Iterator<Item = (&RuntimeId, &RuntimeDirectoryEntry)> {
        self.entries.iter()
    }

    pub fn keys(&self) -> impl Iterator<Item = &RuntimeId> {
        self.entries.keys()
    }

    pub fn contains_key(&self, id: &RuntimeId) -> bool {
        self.entries.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}
