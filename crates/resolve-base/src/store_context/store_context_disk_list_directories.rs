use super::StoreContext;
use crate::disk_paths::list_subdirectories;

impl StoreContext<'_> {
    pub(super) fn disk_list_directories(&self, path: &str) -> Vec<String> {
        self.memoized("list_directories", path, |m| &mut m.list_directories, || {
            Ok(self.read("disk:read_dir", || list_subdirectories(&self.disk_path(path))))
        })
    }
}
