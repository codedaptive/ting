//! `find_ignored_embedded_repos`: embedded repos a repo's own ignore rules hide, when the project opted them in.

use std::path::Path;

use source_files_ignore::defaults_only_ignore;
use crate::find_nested_git_repos::find_nested_git_repos;
use ::shared::GitignoreRules;
use crate::list_ignored_dirs::list_ignored_dirs;
use source_files_paths::normalize_path;
use ccvcslib::Vcs;

/// The fork's `findIgnoredEmbeddedRepos`: opt-in only. Without `include_ignored`, a gitignored folder (even one full
/// of clones) is left untouched, as every other tool leaves it. With it, the repos below each gitignored folder of
/// `repo_dir` that the opt-in covers, relative to `repo_dir` with a trailing slash. A whole folder opted in brings
/// every repo below it; otherwise each repo root is matched on its own, so `repos/a/` opts in that child even when
/// the ignore rule names its parent `repos/`. `prefix` is `repo_dir`'s scan-root-relative path. Default-ignored
/// folders are always skipped; below each gitignored folder, the nested search does not enter the index folders
/// (`.ccting`, every `.ccting-*`, `.codegraph`, every `.codegraph-*`, and `folder`), though a gitignored folder is
/// searched whatever its name, as the fork's is. `vcs` lists the ignored folders and classifies the folders searched.
pub(crate) fn find_ignored_embedded_repos(
    vcs: &dyn Vcs,
    repo_dir: &Path,
    include_ignored: Option<&GitignoreRules>,
    prefix: &str,
    folder: &str,
) -> Vec<String> {
    let Some(include_ignored) = include_ignored else {
        return Vec::new();
    };
    let defaults = defaults_only_ignore();
    let opted_in = |rel: &str| include_ignored.ignores(&normalize_path(&format!("{prefix}{rel}")));
    let mut repos = Vec::new();
    for dir in list_ignored_dirs(vcs, repo_dir) {
        if defaults.ignores(&dir) {
            continue;
        }
        let nested = find_nested_git_repos(vcs, &repo_dir.join(&dir), &dir, folder);
        if opted_in(&dir) {
            repos.extend(nested);
        } else {
            repos.extend(nested.into_iter().filter(|repo| opted_in(repo)));
        }
    }
    repos
}
