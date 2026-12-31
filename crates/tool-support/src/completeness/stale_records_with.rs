use super::inside_root;
use crate::folder::SparseTop;
use crate::handlers::xiu::stale_unless_left_out_with;
use ::ccvcslib::Vcs;
use ::shared::git::default_vcs;
use ::shared::{FileRecord, FileSource};
use std::path::Path;

pub fn stale_records_with(
    files: &dyn FileSource,
    root: &Path,
    top: &SparseTop,
    records: &[FileRecord],
) -> Vec<String> {
    stale_records_in(&default_vcs(), files, root, top, records)
}

pub(super) fn stale_records_in(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    top: &SparseTop,
    records: &[FileRecord],
) -> Vec<String> {
    records
        .iter()
        .filter(|record| {
            inside_root(&record.path)
                && stale_unless_left_out_with(
                    vcs,
                    files,
                    top,
                    &record.path,
                    Some(record),
                    &root.join(&record.path),
                )
        })
        .map(|record| record.path.clone())
        .collect()
}
