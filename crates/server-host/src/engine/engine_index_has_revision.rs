use super::Engine;
use ::index::INDEXED_AT_COMMIT_KEY;
use ::store::{StoreError, SyncReads};
use std::path::Path;

impl Engine {
    pub(crate) fn index_has_revision(&self, root: &Path, folder: Option<&str>) -> bool {
        let revision = match self.own_layer_open(root, folder) {
            Some(Ok(layer)) => layer.own_metadata(INDEXED_AT_COMMIT_KEY),
            Some(Err(StoreError::NoIndex { .. })) => return false,
            Some(Err(_)) => return true,
            None => match self.projects.open_index_reader_in(root, folder, |reader| {
                SyncReads::metadata(reader, INDEXED_AT_COMMIT_KEY)
            }) {
                None => return self.projects.is_fenced_in(root, folder),
                Some(Err(_)) => return self.projects.index_built_in(root, folder),
                Some(Ok(metadata)) => metadata,
            },
        };
        revision.map_or(true, |value| value.is_some_and(|text| !text.is_empty()))
    }
}
