use std::path::Path;

use ::shared::{FileSource, FileSourceError};

pub(crate) fn path_exists(files: &dyn FileSource, path: &Path) -> bool {
    matches!(files.metadata(path), Ok(_) | Err(FileSourceError::NotAFile))
}
