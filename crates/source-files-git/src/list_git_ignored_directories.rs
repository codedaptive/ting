//! `list_git_ignored_directories`: the ignored, untracked folders git reports for a root.

use std::path::Path;

use ccvcslib::Vcs;
use source_model::normalize_path;

/// The fork's `listGitIgnoredDirectories`: the collapsed ignored entries `vcs` lists in `root` (`ignored_folders`),
/// each relative to `root` (also when `root` is a subfolder of the repo) with a trailing slash, an ignored file's too.
/// `ScopeIgnore` uses them as literal paths, so nested `.gitignore` effects prune the same folders the indexer skips,
/// and `git_visible_files` reads them for its ignored tally. The
/// whole-directory entry is left out; any failure gives none.
pub fn list_git_ignored_directories(vcs: &dyn Vcs, root: &Path) -> Vec<String> {
    let Ok(entries) = vcs.ignored_folders(root) else {
        return Vec::new();
    };
    entries
        .iter()
        .map(|raw| {
            let entry = normalize_path(raw);
            if entry.ends_with('/') {
                entry
            } else {
                format!("{entry}/")
            }
        })
        .collect()
}
