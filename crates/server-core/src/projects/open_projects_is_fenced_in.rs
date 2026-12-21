use super::fenced::fenced;
use super::{folder_key, OpenProjects};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

impl OpenProjects {
    pub fn is_fenced_in(&self, root: &Path, folder: Option<&str>) -> bool {
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.fences.is_empty() && table.file_fences.is_empty() {
            return false;
        }
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        if table.file_fences.is_empty() {
            return fenced(&table, &id, &[]);
        }
        drop(table);
        let stack = self.stack_of(&id);
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        fenced(&table, &id, &stack)
    }
}
