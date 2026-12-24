use std::path::Path;

use super::read::read_state;
use super::remove_store_files::remove_store_files;
use super::unnamed_files::unnamed_files;
use super::Registry;
use crate::location::search_index_file_path;
use crate::StoreError;

impl Registry {
    pub fn remove_unnamed_file(&self, path: &Path) -> Result<bool, StoreError> {
        self.transaction(|rows| {
            let state = read_state(rows)?;
            if !unnamed_files(&self.state_dir, &state, Some(path))?.contains_key(path) {
                return Ok(false);
            }
            if path.file_stem().is_some_and(|stem| stem.to_string_lossy().ends_with(".search")) {
                remove_store_files(path, path)?;
            } else {
                remove_store_files(path, &search_index_file_path(path))?;
            }
            Ok(true)
        })
    }
}
