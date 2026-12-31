use std::path::Path;

use ::shared::FileSource;
use crate::discover::defaults_only_ignore;
use crate::discover::find_nested_git_repos;
use ::shared::GitignoreRules;
use crate::discover::list_ignored_dirs;
use crate::discover::normalize_path;
use ccvcslib::Vcs;

pub(in crate::discover) fn find_ignored_embedded_repos(
    vcs: &dyn Vcs,
    files: &dyn FileSource,
    repo_dir: &Path,
    include_ignored: Option<&GitignoreRules>,
    prefix: &str,
    folder: &str,
) -> Option<Vec<String>> {
    let Some(include_ignored) = include_ignored else {
        return Some(Vec::new());
    };
    let defaults = defaults_only_ignore();
    let opted_in = |rel: &str| include_ignored.ignores(&normalize_path(&format!("{prefix}{rel}")));
    let mut repos = Vec::new();
    for dir in list_ignored_dirs(vcs, repo_dir)? {
        if defaults.ignores(&dir) {
            continue;
        }
        let nested = find_nested_git_repos(vcs, files, &repo_dir.join(&dir), &dir, folder);
        if opted_in(&dir) {
            repos.extend(nested);
        } else {
            repos.extend(nested.into_iter().filter(|repo| opted_in(repo)));
        }
    }
    Some(repos)
}
