use super::open_projects_folder_key::folder_key;
use super::{OpenProject, OpenProjects, ProjectHandle, ProjectTable};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::{Arc, MutexGuard};
use std::time::Instant;

pub(super) const SHUTTING_DOWN: &str = "The server is shutting down.";

impl OpenProjects {
    pub fn open_in(
        &self,
        root: &Path,
        folder: Option<&str>,
    ) -> Result<Arc<dyn ProjectHandle>, String> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let mut table = self.unfenced_table(&root, key.as_deref())?;
        if let (Some(hook), None) = (&self.open_hook, &key) {
            if !table.rows.iter().any(|r| r.root == root && r.folder.is_none()) {
                drop(table);
                hook(&root);
                table = self.unfenced_table(&root, key.as_deref())?;
            }
        }
        let id = (root, key);
        let take_handle = |table: &mut ProjectTable| {
            let i = table.rows.iter().position(|r| r.root == id.0 && r.folder == id.1)?;
            Some(table.rows.remove(i).handle)
        };
        let handle = loop {
            if let Some(handle) = take_handle(&mut table) {
                break handle;
            }
            if table.opening.contains(&id) {
                drop(self.changed.wait(table).unwrap_or_else(|e| e.into_inner()));
                table = self.unfenced_table(&id.0, id.1.as_deref())?;
                continue;
            }
            table.opening.insert(id.clone());
            drop(table);
            let opened = self.open_new(&id.0, id.1.as_deref());
            table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.opening.remove(&id);
            self.changed.notify_all();
            let opened = opened?;
            if table.closed {
                return Err(SHUTTING_DOWN.to_string());
            }
            if table.fences.iter().any(|(r, k)| *r == id.0 && *k == id.1) {
                drop(opened);
                drop(table);
                table = self.unfenced_table(&id.0, id.1.as_deref())?;
                continue;
            }
            break take_handle(&mut table).unwrap_or(opened);
        };
        table.rows.push(OpenProject {
            root: id.0,
            folder: id.1,
            handle: handle.clone(),
            used_at: Instant::now(),
            pinned: false,
        });
        self.changed.notify_all();
        Ok(handle)
    }

    pub(super) fn unfenced_table(
        &self,
        root: &Path,
        key: Option<&str>,
    ) -> Result<MutexGuard<'_, ProjectTable>, String> {
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if table.closed {
                return Err(SHUTTING_DOWN.to_string());
            }
            if !table.fences.iter().any(|(r, k)| r == root && k.as_deref() == key) {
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
