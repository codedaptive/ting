use super::open_projects_folder_key::folder_key;
use super::project_id::ProjectId;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

impl OpenProjects {
    pub fn release_fenced_in<T>(&self, root: &Path, folder: Option<&str>, work: impl FnOnce() -> T) -> T {
        let canonical = canonical_with_missing_tail(root);
        let key = folder_key(&canonical, folder);
        let id = (canonical, key);
        self.table
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .fences
            .push(id.clone());
        let fence = Fence { projects: self, id };
        let table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        drop(
            self.changed
                .wait_while(table, |table| table.index_readers.contains(&fence.id))
                .unwrap_or_else(|e| e.into_inner()),
        );
        self.release_in(root, folder);
        work()
    }
}

struct Fence<'a> {
    projects: &'a OpenProjects,
    id: ProjectId,
}

impl Drop for Fence<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.fences.iter().position(|id| *id == self.id) {
            table.fences.remove(i);
        }
        self.projects.changed.notify_all();
    }
}
