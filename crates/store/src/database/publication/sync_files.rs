use std::path::{Path, PathBuf};

use super::checkpointed_files::checkpointed_files;
use crate::database::base::sync_file::sync_file;
use crate::StoreError;

pub(super) fn sync_files(path: &Path) -> Result<Vec<PathBuf>, StoreError> {
    let files = checkpointed_files(path)?;
    for file in &files {
        sync_file(file)?;
    }
    Ok(files)
}
