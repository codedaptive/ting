use std::path::Path;

use super::search_writer::SearchWriter;
use ::store::location::{remove_database_files, search_delta_path, search_index_file_path};
use crate::search::corpus::remove_base_files::remove_base_files;

impl SearchWriter {
    pub fn discard(&mut self, db_path: &Path) -> Result<(), String> {
        let sidecar = search_index_file_path(db_path);
        if sidecar == self.sidecar {
            self.abort_batch();
            self.handles = None;
        }
        let removed = remove_database_files(&sidecar)
            .and_then(|()| remove_database_files(&search_delta_path(&sidecar)));
        remove_base_files(&sidecar, None);
        removed.map_err(|err| format!("search sidecar: deleting {}: {err}", sidecar.display()))
    }
}
