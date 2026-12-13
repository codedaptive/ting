//! `read_rule_file_patterns`: the lines of a list of ignore-rule files, joined in list order.

use std::path::{Path, PathBuf};

/// The lines `read` gives for each of `files`, in order. `read` is called once per path; a path it answers `None`
/// for (a file that isn't there) adds nothing. The reader is a parameter so the order and skipping are testable
/// without touching the filesystem.
pub(crate) fn read_rule_file_patterns(
    files: impl IntoIterator<Item = PathBuf>,
    mut read: impl FnMut(&Path) -> Option<Vec<String>>,
) -> Vec<String> {
    files.into_iter().filter_map(|path| read(&path)).flatten().collect()
}
