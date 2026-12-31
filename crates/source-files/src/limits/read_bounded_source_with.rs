use std::path::Path;

use super::{BoundedSource, SourceStat, MAX_SOURCE_FILE_SIZE_BYTES};
use ::shared::{FileRead, FileSource, FileSourceError};

pub fn read_bounded_source_with(files: &dyn FileSource, path: &Path) -> Result<BoundedSource, FileSourceError> {
    files.read_file(path, MAX_SOURCE_FILE_SIZE_BYTES).map(bounded_source)
}

pub(super) fn bounded_source(read: FileRead) -> BoundedSource {
    BoundedSource {
        stat: SourceStat { size: read.size, modified_at: read.modified_at.unwrap_or(0) },
        bytes: read.bytes,
    }
}
