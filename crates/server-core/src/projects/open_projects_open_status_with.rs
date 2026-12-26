use super::open_projects_open_status_in::{available, Opening};
use super::status_open::StatusOpen;
use super::{folder_key, OpenProjects, ProjectHandle};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

impl OpenProjects {
    pub fn open_status_with<T>(
        &self,
        root: &Path,
        folder: Option<&str>,
        open: impl FnOnce() -> (T, Option<Arc<dyn ProjectHandle>>),
    ) -> T {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if available(&table, &id) != Ok(true)
            || table.status_opening.contains_key(&id)
            || table.status.iter().any(|entry| entry.id == id)
        {
            drop(table);
            return open().0;
        }
        table.status_opening.insert(id.clone(), false);
        drop(table);

        let mut opening = Opening { projects: self, id: &id, finished: false };
        let stamp = self.stamp_of(&id);
        let (value, handle) = open();
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if available(&table, &id) == Ok(true) && !table.status_opening[&id] {
            if let Some(handle) = handle {
                let now = Instant::now();
                table.status.push(StatusOpen {
                    id: id.clone(),
                    handle,
                    stamp,
                    used_at: now,
                    opened_at: now,
                    pinned: false,
                });
            }
        }
        opening.finish(&mut table);
        value
    }
}
