//! `would_index`: whether discovery would index one path under a root, and for a no, why.
//! Tested by the integration tests in tests/would_index.rs (real folders, so no sibling unit test).

use std::path::Path;

use crate::would_index_all::would_index_all;
use crate::index_answer::IndexAnswer;
use source_files_paths::ScanConfig;

/// Whether `scan_directory(root, config)` would list `path` (or the same file under another case's spelling), for
/// tools (a file that is not indexed answers so, not stale) and `changed`. `path` is root-relative or absolute under
/// `root`; `config` is the project's, from `load_scan_config(root)`. It runs at most one scan of the root: for many
/// paths, `would_index_all` runs one for all.
pub fn would_index(root: &Path, path: &Path, config: &ScanConfig) -> IndexAnswer {
    would_index_all(root, &[path], config)[0]
}
