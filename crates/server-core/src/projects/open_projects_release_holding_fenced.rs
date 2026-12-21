use super::project_id::ProjectId;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

impl OpenProjects {
    pub fn release_holding_fenced<T>(&self, store_file: &Path, work: impl FnOnce() -> T) -> T {
        let file = canonical_with_missing_tail(store_file);
        let ids: HashSet<ProjectId> = {
            let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
            table.file_fences.push(file.clone());
            let rows = table.rows.iter()
                .filter(|row| row.stack.contains(&file))
                .map(|row| (row.root.clone(), row.folder.clone()));
            let status = table.status.iter()
                .filter(|entry| entry.stack.contains(&file))
                .map(|entry| entry.id.clone());
            let retired = table.status_retired.iter()
                .filter(|(_, stack, _)| stack.contains(&file))
                .map(|(id, _, _)| id.clone());
            rows.chain(status).chain(retired).collect()
        };
        let _fence = FileFence { projects: self, file };
        for id in ids {
            self.release_id(id);
        }
        work()
    }
}

struct FileFence<'a> {
    projects: &'a OpenProjects,
    file: PathBuf,
}

impl Drop for FileFence<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.file_fences.iter().position(|file| file == &self.file) {
            table.file_fences.swap_remove(i);
        }
        self.projects.changed.notify_all();
    }
}
