//! `find_unindexed_ignored_repos`: the gitignored child repos a default scan skips.

use std::path::Path;

use crate::find_unindexed_ignored_repos_with::find_unindexed_ignored_repos_with;
use source_files_paths::ScanConfig;
use shared::git::default_vcs;

/// The fork's `findUnindexedIgnoredRepos`, the inverse of the ignored side of `discover_embedded_repo_roots`: the
/// repos below a gitignored folder of `root` that `include_ignored` does not opt in, root-relative with a trailing
/// slash, so a caller can name them and offer the opt-in. Default-ignored folders are skipped; below each ignored
/// folder, the nested search does not enter the index folders `config.index_folder` names, though an ignored folder
/// is searched whatever its name, as the fork's is. Empty for a root git does not know; at most 100.
pub fn find_unindexed_ignored_repos(root: &Path, config: &ScanConfig) -> Vec<String> {
    find_unindexed_ignored_repos_with(&default_vcs(), root, config)
}
