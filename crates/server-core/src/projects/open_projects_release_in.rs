use super::open_projects_folder_key::folder_key;
use super::project_id::ProjectId;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

const IN_USE_POLL: Duration = Duration::from_millis(5);

impl OpenProjects {
    pub fn release_in(&self, root: &Path, folder: Option<&str>) -> bool {
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        let releasing = Releasing { projects: self, id: &id };
        let (released, status, retired) = {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.releasing.push(id.clone());
            if let Some(cancelled) = table.status_opening.get_mut(&id) {
                *cancelled = true;
            }
            let row = table.rows.iter().position(|r| r.root == id.0 && r.folder == id.1);
            let row = row.map(|i| table.rows.remove(i));
            let status = table.status.iter().position(|entry| entry.id == id)
                .map(|i| table.status.swap_remove(i));
            let retired: Vec<_> = table.status_retired.extract_if(.., |(key, _)| *key == id).collect();
            self.changed.notify_all();
            (row, status, retired)
        };
        let held = released.is_some();
        if let Some(row) = released {
            while Arc::strong_count(&row.handle) > 1 {
                std::thread::sleep(IN_USE_POLL);
            }
            drop(row);
        }
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        drop(self.changed.wait_while(table, |table| {
            table.index_reads.contains_key(&id)
        }).unwrap_or_else(|e| e.into_inner()));
        let start = Instant::now();
        let remaining = || self.status_read_bound.saturating_sub(start.elapsed());
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        drop(self.changed.wait_timeout_while(table, remaining(), |table| {
            table.status_opening.contains_key(&id)
        }).unwrap_or_else(|e| e.into_inner()));
        while status.as_ref().is_some_and(|entry| Arc::strong_count(&entry.handle) > 1)
            || retired.iter().any(|(_, reader)| reader.strong_count() > 0)
        {
            let wait = remaining().min(IN_USE_POLL);
            if wait.is_zero() {
                break;
            }
            std::thread::sleep(wait);
        }
        drop(status);
        drop(retired);
        drop(releasing);
        self.tell_released(&[id]);
        held
    }
}

struct Releasing<'a> {
    projects: &'a OpenProjects,
    id: &'a ProjectId,
}

impl Drop for Releasing<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.releasing.iter().position(|id| id == self.id) {
            table.releasing.swap_remove(i);
        }
        self.projects.changed.notify_all();
    }
}
