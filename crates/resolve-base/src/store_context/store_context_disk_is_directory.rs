use super::{ContextReads, StoreContext};
use ::shared::DirState;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn disk_dir_state(&self, path: &str) -> DirState {
        self.memoized("is_directory", path, |m| &mut m.is_directory, || {
            Ok(Some(self.read("disk:is_dir", || {
                self.source.dir_state(&self.disk_path(path))
            })))
        })
        .unwrap_or(DirState::NotRead)
    }
}
