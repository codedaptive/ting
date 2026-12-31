use std::path::Path;

use super::unnamed_match::UnnamedMatch;
use super::unnamed_twins::unnamed_twins;
use ::shared::{FileSource, UnnamedEntry};

pub(super) fn read_unnamed_twins(
    files: &dyn FileSource,
    root: &Path,
    dir: &Path,
    entries: &[UnnamedEntry],
) -> Vec<UnnamedMatch> {
    match files.unnamed_paths(dir) {
        Ok(raw) => unnamed_twins(root, dir, entries, &raw).collect(),
        Err(_) => unnamed_twins(root, dir, entries, &[]).collect(),
    }
}
