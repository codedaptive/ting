use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_read_file(&self, path: &str) -> Option<String> {
        self.memoized("read_file", path, |m| &mut m.file_text, || {
            Ok(self.read("disk:read_file", || std::fs::read_to_string(self.disk_path(path)).ok()))
        })
    }
}
