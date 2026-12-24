use super::open_projects_folder_key::folder_key;
use super::project_id::ProjectId;
use super::OpenProjects;
use ::shared::git::canonical_with_missing_tail;
use std::path::Path;

impl OpenProjects {
    pub fn read_index_in<T>(
        &self,
        root: &Path,
        folder: Option<&str>,
        read: impl FnOnce(&dyn ::store::OverlayBase) -> T,
    ) -> Option<Result<T, String>> {
        let open = self.index_reader.as_ref()?;
        let canonical = canonical_with_missing_tail(root);
        let key = folder_key(&canonical, folder);
        let id = (canonical, key);
        let mut table = self.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.fences.contains(&id) {
            return None;
        }
        table.index_readers.push(id.clone());
        drop(table);
        let reading = IndexReading { projects: self, id };
        Some(open(&reading.id.0, folder).map(|base| read(&*base)))
    }
}

struct IndexReading<'a> {
    projects: &'a OpenProjects,
    id: ProjectId,
}

impl Drop for IndexReading<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(i) = table.index_readers.iter().position(|id| *id == self.id) {
            table.index_readers.remove(i);
        }
        self.projects.changed.notify_all();
    }
}
