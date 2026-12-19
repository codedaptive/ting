use super::StoreContext;
use crate::disk_paths::is_known_path;

impl StoreContext<'_> {
    pub(super) fn known_file_if_loaded(&self, path: &str) -> Option<bool> {
        self.memo.lock().ok()?.files.as_ref().map(|files| is_known_path(&files.1, path))
    }
}
