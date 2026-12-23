use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_file_indexed(&self, path: &str) -> bool {
        self.method("is_indexed_file", || {
            self.remembered_files("is_indexed_file", |files| files.1.contains(path)).unwrap_or_else(|| {
                let file = self.read("file_by_path", || self.store.file_by_path(path));
                self.keep(file).is_some()
            })
        })
    }
}
