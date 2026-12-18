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
    ) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let mut table = self.unfenced_table(&root, key.as_deref())?;
        let Some(i) = table.rows.iter().position(|r| r.root == root && r.folder == key) else {
            drop(table);
            return self.open_new(&root, key.as_deref());
        };
        let mut row = table.rows.remove(i);
        row.used_at = Instant::now();
        row.pinned = false;
        let handle = row.handle.clone();
        table.rows.push(row);
        self.changed.notify_all();
        Ok(handle)
    }
}
