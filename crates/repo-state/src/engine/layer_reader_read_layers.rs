use std::path::Path;

use super::layer_reader::LayerReader;
use super::{HeldVerdict, SparseNotRead};
use ::shared::{empty_if_missing, FileSourceError};

impl LayerReader<'_> {
    pub(super) fn read_layers<T: Default>(
        &self,
        path: &Path,
        rel: &str,
        commit: Result<T, FileSourceError>,
        disk: impl FnOnce() -> Result<T, FileSourceError>,
        held_on_disk: impl FnOnce(&T) -> Result<bool, SparseNotRead>,
    ) -> Result<(T, T), FileSourceError> {
        match self.folder_verdict(rel) {
            HeldVerdict::Held => return Ok((empty_if_missing(commit)?, disk()?)),
            HeldVerdict::Unknown => return Err(SparseNotRead.into()),
            HeldVerdict::NotHeld => {}
        }
        let (commit, missing) = match commit {
            Err(error @ (FileSourceError::NotFound | FileSourceError::NotADirectory)) => {
                (T::default(), Some(error))
            }
            other => (other?, None),
        };
        let disk = empty_if_missing(disk())?;
        if let Some(error) = missing {
            if !held_on_disk(&disk)? && !self.has_held_descendant(path, rel)? {
                return Err(error);
            }
        }
        Ok((commit, disk))
    }
}
