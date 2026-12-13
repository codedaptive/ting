//! `is_ignored_by_enclosing_repo`: whether the repo a folder sits in ignores the folder itself.

use std::path::Path;

use ccvcslib::Vcs;

/// The fork's `isIgnoredByEnclosingRepo`: the working copy `root` is in ignores `root` (made absolute), as `vcs`
/// answers. Git then lists nothing inside `root`, so the git listing steps aside for the directory walk; a failed
/// answer is not ignored. Asked only of a folder below its repo's root.
pub fn is_ignored_by_enclosing_repo(vcs: &dyn Vcs, root: &Path) -> bool {
    let absolute = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    vcs.is_ignored(root, &absolute).unwrap_or(false)
}
