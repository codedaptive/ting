use std::path::Path;

use persistence_kit::RowStore;

use super::leased::leased;
use super::read::read_state;
use super::remove_store_files::remove_store_files;
use super::unnamed_files::unnamed_files;
use super::{LeasedStore, OwnLayerKey, Registry};
use crate::location::{search_index_file_path, search_tier_store_file, IdentityName};
use crate::StoreError;

impl Registry {
    pub fn remove_unnamed_file(&self, path: &Path) -> Result<bool, StoreError> {
        self.transaction(|rows| {
            let state = read_state(rows)?;
            if !unnamed_files(&self.state_dir, &state, Some(path))?.contains_key(path) {
                return Ok(false);
            }
            let store = search_tier_store_file(path).unwrap_or_else(|| path.to_path_buf());
            if lease_names(rows, &store)? {
                return Ok(false);
            }
            remove_store_files(path, &search_index_file_path(&store))?;
            Ok(true)
        })
    }
}

fn lease_names(rows: &dyn RowStore, store: &Path) -> Result<bool, StoreError> {
    let leased_store = match IdentityName::of(store) {
        Some(IdentityName::Graph(identity)) => LeasedStore::Graph(identity),
        Some(IdentityName::Own(own)) => LeasedStore::Generation {
            key: OwnLayerKey { folder: own.folder, index_folder: own.index_folder },
            generation: own.generation,
        },
        None => return Ok(false),
    };
    leased(rows, &leased_store)
}
