use super::{ContextReads, StoreContext};
use crate::disk_paths::{list_subdirectories, source_subdirectories};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.memoized("list_directories", path, |m| &mut m.list_directories, || {
            Ok(self.read("disk:read_dir", || match &self.source {
                Some(source) => source_subdirectories(source.as_ref(), &self.disk_path(path)),
                None => list_subdirectories(&self.disk_path(path)),
            }))
        })
    }
}
