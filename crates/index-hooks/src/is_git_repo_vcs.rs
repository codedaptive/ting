//! `is_git_repo_vcs`: whether a project is inside a working copy.

use std::path::Path;

use ::repo_state::Vcs;

/// The fork's `isGitRepo`: `vcs` finds a working-copy root for `project_root`. False on any error (not a working
/// copy, the system missing or failing).
pub fn is_git_repo_vcs(vcs: &dyn Vcs, project_root: &Path) -> bool {
    vcs.working_copy_root(project_root).is_ok()
}
