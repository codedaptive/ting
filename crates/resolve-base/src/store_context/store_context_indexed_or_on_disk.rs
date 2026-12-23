use super::{ContextReads, StoreContext};
use crate::disk_paths::{disk_entry_exists, source_entry_exists};

impl<S: ContextReads> StoreContext<'_, S> {
    pub(super) fn indexed_or_on_disk(&self, path: &str) -> bool {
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
        indexed
            || self.read("disk:is_file", || match &self.source {
                Some(source) => source_entry_exists(source.as_ref(), &self.root, path),
                None => disk_entry_exists(&self.root, path),
            })
    }
}
