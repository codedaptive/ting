//! `scan_directory`: the source files to index below a root.

use std::path::Path;

use crate::scan_directory_with_options::scan_directory_with_options;
use source_files_paths::ScanConfig;

/// The fork's `scanDirectory`: root-relative, `/`-separated paths of the files to index. When git knows `root`, the
/// files it shows (tracked, and untracked but not ignored, at every level; embedded repos, active submodules and
/// unexpanded gitlinks entered; nested worktrees skipped) within the workspace scope, plus what `include` forces in,
/// kept when `is_source_file` says so. Otherwise, or when a git listing fails, a directory walk that applies the
/// same defaults, every folder's `.gitignore`, and the root repo's `info/exclude` and `core.excludesFile`.
pub fn scan_directory(root: &Path, config: &ScanConfig) -> Vec<String> {
    scan_directory_with_options(root, config, None, None)
}
