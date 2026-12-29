use super::stale_records_with;
use crate::folder::sparse_top_of;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use std::path::Path;

pub fn stale_files_with(files: &dyn FileSource, root: &Path, records: &[FileRecord]) -> Vec<String> {
    if records.is_empty() {
        return Vec::new();
    }
    stale_records_with(files, root, &sparse_top_of(&default_vcs(), root), records)
}
