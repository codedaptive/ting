use std::path::Path;

use crate::discover::find_unindexed_ignored_repos_with;
use crate::discover::ScanConfig;
use shared::git::default_vcs;

pub fn find_unindexed_ignored_repos(root: &Path, config: &ScanConfig) -> Vec<String> {
    find_unindexed_ignored_repos_with(&default_vcs(), &crate::DiskFileSource, root, config)
}
