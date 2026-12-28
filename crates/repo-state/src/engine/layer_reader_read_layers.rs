use std::path::Path;

use super::layer_reader::LayerReader;
use ::shared::{empty_if_missing, FileSourceError};

impl LayerReader<'_> {
    pub(super) fn read_layers<T: Default>(
        &self,
        path: &Path,
        rel: &str,
        commit: Result<T, FileSourceError>,
        disk: impl FnOnce() -> Result<T, FileSourceError>,
        held_on_disk: impl FnOnce(&T) -> bool,
    ) -> Result<(T, T), FileSourceError> {
        if !self.folder_left_out(rel) {
            return Ok((empty_if_missing(commit)?, disk()?));
        }
        let (commit, missing) = match commit {
            Err(error @ (FileSourceError::NotFound | FileSourceError::NotADirectory)) => {
                (T::default(), Some(error))
            }
            other => (other?, None),
        };
        let disk = empty_if_missing(disk())?;
        if let Some(error) = missing {
            if !held_on_disk(&disk) && !self.has_held_descendant(path, rel) {
                return Err(error);
            }
        }
        Ok((commit, disk))
    }
}
