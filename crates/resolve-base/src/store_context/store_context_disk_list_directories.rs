use super::{ContextReads, StoreContext};
use crate::disk_paths::source_subdirectories;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.memoized("list_directories", path, |m| &mut m.list_directories, || {
            Ok(self.read("disk:read_dir", || {
                source_subdirectories(self.source.as_ref(), &self.disk_path(path))
            }))
        })
    }
}
