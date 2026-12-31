use std::path::PathBuf;

use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_path(&self, path: &str) -> PathBuf {
        if path.is_empty() {
            self.root.clone()
        } else {
            self.root.join(path)
        }
    }
}
