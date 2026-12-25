use std::path::Path;

use super::search_writer::SearchWriter;
use ::store::location::{remove_database_files, search_delta_path};
use crate::search::corpus::remove_base_files::remove_base_files;

impl SearchWriter {
    pub fn discard(&mut self, search_path: &Path) -> Result<(), String> {
        if search_path == self.sidecar {
            self.abort_batch();
            self.handles = None;
        }
        let removed = remove_database_files(search_path)
            .and_then(|()| remove_database_files(&search_delta_path(search_path)));
        remove_base_files(search_path, None);
        removed.map_err(|err| format!("search sidecar: deleting {}: {err}", search_path.display()))
    }
}
