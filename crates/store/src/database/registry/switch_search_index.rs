use std::path::Path;

use super::switch_search_rows::switch_search_rows;
use super::Registry;
use crate::database::base::file_error::file_error;
use crate::database::base::sync_file::sync_file;
use crate::database::base::sync_folder::sync_folder;
use crate::location::search_index_files;
use crate::StoreError;

impl Registry {
    pub fn switch_search_index(&self, graph_id: i64, file: &Path) -> Result<i64, StoreError> {
        let files = search_index_files(file).map_err(|error| file_error(file, error))?;
        for path in &files {
            sync_file(path)?;
        }
        if !files.is_empty() {
            sync_folder(file)?;
        }
        self.transaction(|rows| switch_search_rows(rows, graph_id, file))
    }
}
