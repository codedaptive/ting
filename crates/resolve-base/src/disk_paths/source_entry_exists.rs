use super::lexical_path_within_root::lexical_path_within_root;
use ::shared::{FileSource, FileSourceError};
use std::path::Path;

pub(crate) fn source_entry_exists(
    source: &dyn FileSource,
    root: &Path,
    path: &str,
) -> Result<bool, FileSourceError> {
    let Some(path) = lexical_path_within_root(root, path) else {
        return Ok(false);
    };
    match source.metadata(&path) {
        Ok(_) | Err(FileSourceError::NotAFile) => Ok(true),
        Err(FileSourceError::NotFound) => Ok(false),
        Err(error) => Err(error),
    }
}
