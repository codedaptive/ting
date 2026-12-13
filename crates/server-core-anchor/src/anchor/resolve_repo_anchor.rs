//! The anchor of a launch directory.

use tool_protocol::RepoAnchor;
use ::shared_paths::canonical_path;
use shared_git::default_vcs;
use vcs_worktree::common_dir;
use vcs_worktree::working_copy_root;
use std::path::Path;

/// The anchor of `launch_dir`. The directory need not exist (a client can report one that has since gone):
/// git is asked from its nearest existing ancestor, and a launch directory with no repository is its own root.
/// The root is the git toplevel only when git also reports a common dir, so a half-answer never anchors on a
/// directory the inside check (same common dir) could not recognise.
pub fn resolve_repo_anchor(launch_dir: &Path) -> RepoAnchor {
    let launch_dir = canonical_path(launch_dir);
    let common_dir = common_dir(&shared_git::default_vcs(), &launch_dir);
    let root = match (&common_dir, working_copy_root(&default_vcs(), &launch_dir)) {
        (Some(_), Some(root)) => root,
        _ => launch_dir.clone(),
    };
    RepoAnchor {
        launch_dir,
        root,
        common_dir,
    }
}
