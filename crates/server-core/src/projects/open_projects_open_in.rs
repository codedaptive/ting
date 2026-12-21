use super::open_projects_folder_key::folder_key;
use super::open_projects_take_or_open::TakeOrOpen;
use super::project_id::ProjectId;
use super::{OpenProject, OpenProjects, ProjectHandle, ProjectTable};
use ::shared::git::canonical_with_missing_tail;
use std::path::{Path, PathBuf};
use std::sync::{Arc, MutexGuard};
use std::time::Instant;

pub(super) const SHUTTING_DOWN: &str = "The server is shutting down.";

pub(super) fn fenced(table: &ProjectTable, id: &ProjectId, stack: &[PathBuf]) -> bool {
    table.fences.contains(id) || table.file_fences.iter().any(|file| stack.contains(file))
}

impl OpenProjects {
    pub fn open_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        let stamp = self.stamp_of(&id);
        let stack = self.stack_of(&id);
        let mut table = self.unfenced_table(&id, &stack)?;
        let mut hook_ran = false;
        loop {
            if let (Some(hook), false) = (&self.open_hook, hook_ran) {
                let due = table
                    .rows
                    .iter()
                    .find(|row| row.root == id.0 && row.folder == id.1)
                    .is_none_or(|row| row.stamp != stamp);
                if due {
                    drop(table);
                    hook(&id.0, id.1.as_deref());
                    hook_ran = true;
                    table = self.unfenced_table(&id, &stack)?;
                }
            }
            let TakeOrOpen::Got { mut table, handle, .. } = self.take_or_open(table, &id, &stamp, &stack)?
            else {
                table = self.unfenced_table(&id, &stack)?;
                continue;
            };
            table.rows.push(OpenProject {
                root: id.0,
                folder: id.1,
                stack,
                stamp,
                handle: handle.clone(),
                used_at: Instant::now(),
                pinned: false,
            });
            self.changed.notify_all();
            return Ok(handle);
        }
    }

    pub(super) fn unfenced_table(
        &self,
        id: &ProjectId,
        stack: &[PathBuf],
    ) -> Result<MutexGuard<'_, ProjectTable>, String> {
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if table.closed {
                return Err(SHUTTING_DOWN.to_string());
            }
            if !fenced(&table, id, stack) {
                return Ok(table);
            }
            table = self.changed.wait(table).unwrap_or_else(|e| e.into_inner());
        }
    }

    pub(super) fn open_new(&self, root: &Path, key: Option<&str>) -> Result<Arc<dyn ProjectHandle>, String> {
        match (key, &self.opener_in) {
            (None, _) => (self.opener)(root),
            (Some(name), Some(opener_in)) => opener_in(root, name),
            (Some(name), None) => Err(format!(
                "This server cannot open an index in the folder {name}."
            )),
        }
    }
}
