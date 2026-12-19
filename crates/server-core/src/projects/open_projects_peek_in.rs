use super::open_projects_folder_key::folder_key;
use super::open_projects_take_or_open::TakeOrOpen;
use super::{OpenProject, OpenProjects, ProjectHandle};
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
        let id = (root, key);
        let stamp = self.stamp_of(&id);
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        let TakeOrOpen::Got {
            mut table,
            handle,
            hook_pending,
        } = self.take_or_open(table, &id, &stamp)?
        else {
            return Ok(None);
        };
        table.rows.push(OpenProject {
            root: id.0,
            folder: id.1,
            stamp,
            handle: handle.clone(),
            used_at: Instant::now(),
            pinned: false,
            hook_pending,
        });
        self.changed.notify_all();
        Ok(Some(handle))
    }
}
