use super::{folder_key, OpenProjects};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::time::Instant;

impl OpenProjects {
    pub fn opened_status_since(&self, root: &Path, folder: Option<&str>, since: Instant) -> bool {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let held = table.status.iter()
            .find(|entry| entry.id == id && entry.opened_at >= since)
            .map(|entry| entry.stamp.clone());
        drop(table);
        held.is_some_and(|stamp| self.stamp_of(&id) == stamp)
    }
}
