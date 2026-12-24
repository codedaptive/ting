use std::fs::OpenOptions;
use std::path::{Path, PathBuf};

use super::checkpointed_files::checkpointed_files;
use crate::database::base::file_error::file_error;
use crate::StoreError;

pub(super) fn sync_files(path: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let files = checkpointed_files(path)?;
    for file in &files {
        OpenOptions::new()
            .write(true)
            .open(file)
            .and_then(|handle| handle.sync_all())
            .map_err(|e| file_error(file, e))?;
    }
    Ok(files)
}
