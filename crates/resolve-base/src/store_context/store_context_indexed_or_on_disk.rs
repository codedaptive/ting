use super::{ContextReads, StoreContext};
use crate::disk_paths::source_entry_exists;
use ::shared::FileSourceError;

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn indexed_or_on_disk(&self, path: &str) -> Result<bool, FileSourceError> {
        let indexed = match self.known_file_if_loaded(path) {
            Some(known) => known,
            None if self.memo.lock().is_ok_and(|memo| memo.keep_files) => {
                self.keep(self.read("file_by_path", || {
                    Ok(self.store.file_by_path(path)?.is_some()
                        || (path.contains('\\')
                            && self.store.file_by_path(&path.replace('\\', "/"))?.is_some()))
                }))
            }
            None => false,
        };
        if indexed {
            return Ok(true);
        }
        self.read("disk:is_file", || {
            source_entry_exists(self.source.as_ref(), &self.root, path)
        })
    }
}
