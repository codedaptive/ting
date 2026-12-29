use super::open_projects_open_in::SHUTTING_DOWN;
use super::project_id::ProjectId;
use super::status_open::StatusOpen;
use super::{folder_key, OpenProjects, ProjectHandle, ProjectTable, StatusOpenError};
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

pub(super) struct Opening<'a> {
    pub(super) projects: &'a OpenProjects,
    pub(super) id: &'a ProjectId,
    pub(super) finished: bool,
}

impl Opening<'_> {
    pub(super) fn finish(&mut self, table: &mut ProjectTable) {
        table.status_opening.remove(self.id);
        self.finished = true;
        self.projects.changed.notify_all();
    }
}

impl Drop for Opening<'_> {
    fn drop(&mut self) {
        if !self.finished {
            let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
            self.finish(&mut table);
        }
    }
}

pub(super) fn available(table: &ProjectTable, id: &ProjectId) -> Result<bool, String> {
    if table.closed {
        return Err(SHUTTING_DOWN.to_string());
    }
    Ok(!table.fences.contains(id) && !table.releasing.contains(id))
}

impl OpenProjects {
    pub fn open_status_in(
        &self,
        root: &Path,
        folder: Option<&str>,
        stamp: Option<String>,
    ) -> Result<Option<Arc<dyn ProjectHandle>>, StatusOpenError> {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        loop {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            if !available(&table, &id)? {
                return Ok(None);
            }
            if table.status_opening.contains_key(&id) {
                drop(self.changed.wait(table).unwrap_or_else(|e| e.into_inner()));
                continue;
            }
            let Some(entry) = table.status.iter_mut().find(|entry| entry.id == id) else {
                table.status_opening.insert(id.clone(), false);
                drop(table);
                break;
            };
            entry.used_at = Instant::now();
            if stamp.is_some() && entry.stamp == stamp {
                return Ok(Some(entry.handle.clone()));
            }
            let handle = entry.handle.clone();
            drop(table);
            self.retire_status(&id, &handle);
        }
        open_uncached(self, &id, folder, stamp)
    }
}

fn open_uncached(
    projects: &OpenProjects,
    id: &ProjectId,
    folder: Option<&str>,
    stamp: Option<String>,
) -> Result<Option<Arc<dyn ProjectHandle>>, StatusOpenError> {
    let mut opening = Opening { projects, id, finished: false };
    let opened: Result<_, StatusOpenError> = match &projects.status_opener {
        Some(open) => open(&id.0, folder),
        None => super::open_status_project(&id.0, &[], folder, None)
            .map(|project| -> Arc<dyn ProjectHandle> { Arc::new(project) }),
    };
    let mut table = projects.table.lock().unwrap_or_else(|e| e.into_inner());
    if !available(&table, id)? || table.status_opening[id] {
        return Ok(None);
    }
    opening.finish(&mut table);
    let handle = opened?;
    table.status.push(StatusOpen {
        id: id.clone(),
        handle: handle.clone(),
        stamp,
        used_at: Instant::now(),
        opened_at: Instant::now(),
        pinned: false,
    });
    Ok(Some(handle))
}
