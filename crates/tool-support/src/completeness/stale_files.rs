use std::path::Path;

use ::shared::FileRecord;
use ::source_files::DiskFileSource;

use super::stale_files_with;

pub fn stale_files(root: &Path, records: &[FileRecord]) -> Vec<String> {
    stale_files_with(&DiskFileSource, root, records)
}
