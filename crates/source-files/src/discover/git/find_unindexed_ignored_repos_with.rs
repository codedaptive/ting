use std::path::Path;

use ::shared::FileSource;
use crate::discover::defaults_only_ignore;
use crate::discover::find_nested_git_repos;
use crate::discover::list_ignored_dirs;
use crate::discover::normalize_path;
use crate::discover::optional_rules;
use crate::discover::ScanConfig;
use ccvcslib::Vcs;

const UNINDEXED_IGNORED_REPO_HINT_CAP: usize = 100;

pub(in crate::discover) fn find_unindexed_ignored_repos_with(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    root: &Path,
    config: &ScanConfig,
) -> Vec<String> {
    if vcs.shared_store(root).is_err() {
        return Vec::new();
    }
    let defaults = defaults_only_ignore();
    let include_ignored = optional_rules(&config.include_ignored);
    let opted_in = |rel: &str| include_ignored.as_ref().is_some_and(|rules| rules.ignores(&normalize_path(rel)));
    let mut repos = Vec::new();
    for dir in list_ignored_dirs(vcs, root).unwrap_or_default() {
        if defaults.ignores(&dir) || opted_in(&dir) {
            continue;
        }
        for repo in find_nested_git_repos(vcs, files, &root.join(&dir), &dir, &config.index_folder) {
            if opted_in(&repo) {
                continue;
            }
            repos.push(repo);
            if repos.len() >= UNINDEXED_IGNORED_REPO_HINT_CAP {
                return repos;
            }
        }
    }
    repos
}
