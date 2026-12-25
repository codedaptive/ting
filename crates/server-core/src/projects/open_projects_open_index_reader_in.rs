use super::project_id::ProjectId;
use super::{folder_key, OpenProjects};
use ::shared::git::canonical_with_missing_tail;
use ::store::OverlayBase;
use std::path::Path;

impl OpenProjects {
    pub fn open_index_reader_in<T>(
        &self,
        root: &Path,
        folder: Option<&str>,
        read: impl FnOnce(&dyn OverlayBase) -> T,
    ) -> Option<Result<T, String>> {
        let open = self.index_reader.as_ref()?;
        let root = canonical_with_missing_tail(root);
        let key = folder_key(&root, folder);
        let id = (root, key);
        let _in_flight = IndexReadInFlight::start(self, &id)?;
        Some(open(&id.0, folder).map(|reader| read(&*reader)))
    }
}

struct IndexReadInFlight<'a> {
    projects: &'a OpenProjects,
    id: &'a ProjectId,
}

impl<'a> IndexReadInFlight<'a> {
    fn start(projects: &'a OpenProjects, id: &'a ProjectId) -> Option<Self> {
        let mut table = projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if table.closed || table.fences.contains(id) || table.releasing.contains(id) {
            return None;
        }
        *table.index_reads.entry(id.clone()).or_default() += 1;
        Some(Self { projects, id })
    }
}

impl Drop for IndexReadInFlight<'_> {
    fn drop(&mut self) {
        let mut table = self.projects.table.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(reads) = table.index_reads.get_mut(self.id) {
            *reads -= 1;
            if *reads == 0 {
                table.index_reads.remove(self.id);
            }
        }
        self.projects.changed.notify_all();
    }
}
