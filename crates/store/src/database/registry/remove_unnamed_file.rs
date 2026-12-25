use std::path::Path;

use super::read::read_state;
use super::remove_store_files::remove_store_files;
use super::unnamed_files::unnamed_files;
use super::Registry;
use crate::location::{search_index_file_path, search_tier_store_file};
use crate::StoreError;

impl Registry {
    pub fn remove_unnamed_file(&self, path: &Path) -> Result<bool, StoreError> {
        self.transaction(|rows| {
            let state = read_state(rows)?;
            if !unnamed_files(&self.state_dir, &state, Some(path))?.contains_key(path) {
                return Ok(false);
            }
            let store = search_tier_store_file(path).unwrap_or_else(|| path.to_path_buf());
            remove_store_files(path, &search_index_file_path(&store))?;
            Ok(true)
        })
    }
}
