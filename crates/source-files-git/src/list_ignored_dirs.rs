//! `list_ignored_dirs`: a repo's gitignored folders.

use std::path::Path;

use ccvcslib::Vcs;

/// The fork's `listIgnoredDirs`: the gitignored folders of the repo at `repo_dir`, collapsed and trailing-slashed,
/// relative to it. Every other `git ls-files` mode is blind to them, and in a multi-repo workspace they are exactly
/// where the child repos live. Asked of `vcs`; any failure gives none.
pub(crate) fn list_ignored_dirs(vcs: &dyn Vcs, repo_dir: &Path) -> Vec<String> {
    let Ok(entries) = vcs.ignored_folders(repo_dir) else {
        return Vec::new();
    };
    entries.into_iter().filter(|entry| entry.ends_with('/')).collect()
}
