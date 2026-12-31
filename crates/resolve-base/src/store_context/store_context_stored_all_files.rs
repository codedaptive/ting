use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn stored_all_files(&self) -> Vec<String> {
        self.method("get_all_files", || {
            self.remembered_files("get_all_files", |files| files.0.clone())
                .unwrap_or_else(|| self.keep(self.read("file_paths", || self.store.file_paths())))
        })
    }
}
