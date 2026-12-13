//! `find_unindexed_ignored_repos_with`: the gitignored child repos a default scan skips, as a given `Vcs` lists them.

use std::path::Path;

use source_files_ignore::defaults_only_ignore;
use crate::find_nested_git_repos::find_nested_git_repos;
use crate::list_ignored_dirs::list_ignored_dirs;
use source_files_paths::normalize_path;
use source_files_ignore::optional_rules;
use source_files_paths::ScanConfig;
use ccvcslib::Vcs;

/// How many skipped repos are named at most: enough to make the point. No production caller says "+N more" past it
/// yet; the CLI's ignored-repo offer (fork codegraph.ts:615-680) will.
const UNINDEXED_IGNORED_REPO_HINT_CAP: usize = 100;

/// The body of `find_unindexed_ignored_repos`, asking `vcs` for the ignored folders and the repos below them.
pub(crate) fn find_unindexed_ignored_repos_with(
    vcs: &dyn Vcs,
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
    for dir in list_ignored_dirs(vcs, root) {
        if defaults.ignores(&dir) || opted_in(&dir) {
            continue;
        }
        for repo in find_nested_git_repos(vcs, &root.join(&dir), &dir, &config.index_folder) {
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
