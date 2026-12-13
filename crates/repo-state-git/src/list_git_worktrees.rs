//! List working copies with their original branches and revisions.
use ccvcslib::{SiblingWorkingCopy, Vcs};
use shared_paths::canonical_path;
use std::path::Path;
use vcs_worktree::nearest_existing_directory;

/// Ask from the nearest existing directory. Keep listing order and canonicalize each live root.
/// A failed listing gives no answer. A missing checkout stays in the listing as reported.
pub fn list_git_worktrees(vcs: &dyn Vcs, dir: &Path) -> Option<Vec<SiblingWorkingCopy>> {
    let cwd = nearest_existing_directory(dir)?;
    let mut siblings = vcs.sibling_working_copies(&cwd).ok()?;
    for tree in &mut siblings {
        tree.root = canonical_path(&tree.root);
    }
    Some(siblings)
}
