use super::{ContextReads, StoreContext};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_is_directory(&self, path: &str) -> bool {
        self.memoized("is_directory", path, |m| &mut m.is_directory, || {
            Ok(self.read("disk:is_dir", || match &self.source {
                Some(source) => source.is_dir(&self.disk_path(path)),
                None => self.disk_path(path).is_dir(),
            }))
        })
    }
}
