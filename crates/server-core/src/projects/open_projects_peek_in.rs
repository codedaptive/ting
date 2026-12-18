use super::open_projects_folder_key::folder_key;
use super::{OpenProjects, ProjectHandle};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

impl OpenProjects {
    pub fn peek_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Result<Option<Arc<dyn ProjectHandle>>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.closed {
            return Err(super::open_projects_open_in::SHUTTING_DOWN.to_string());
        }
        if table.fences.iter().any(|(r, k)| *r == root && *k == key) {
            return Ok(None);
        }
        let Some(i) = table.rows.iter().position(|r| r.root == root && r.folder == key) else {
            drop(table);
            return self.open_new(&root, key.as_deref()).map(Some);
        };
        let mut row = table.rows.remove(i);
        row.used_at = Instant::now();
        row.pinned = false;
        let handle = row.handle.clone();
        table.rows.push(row);
        self.changed.notify_all();
        Ok(Some(handle))
    }
}
