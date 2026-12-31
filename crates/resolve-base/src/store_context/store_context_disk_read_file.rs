use super::{ContextReads, StoreContext};
use ::shared::read_text;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_read_file(&self, path: &str) -> Option<String> {
        self.memoized("read_file", path, |m| &mut m.file_text, || {
            Ok(self.read("disk:read_file", || {
                read_text(self.source.as_ref(), &self.disk_path(path), u64::MAX)
            }))
        })
    }
}
