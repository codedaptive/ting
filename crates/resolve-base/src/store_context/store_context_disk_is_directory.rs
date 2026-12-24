use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_is_directory(&self, path: &str) -> bool {
        self.memoized("is_directory", path, |m| &mut m.is_directory, || {
            Ok(self.read("disk:is_dir", || self.source.is_dir(&self.disk_path(path))))
        })
    }
}
