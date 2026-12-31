use super::{ContextReads, StoreContext};
use crate::disk_paths::is_known_path;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn known_file_if_loaded(&self, path: &str) -> Option<bool> {
        self.memo.lock().ok()?.files.as_ref().map(|files| is_known_path(&files.1, path))
    }
}
