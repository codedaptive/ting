//! `sync_hook_installed_in`: whether the project's sync block is in any of the hooks of a given hooks folder.

use std::path::{Path, PathBuf};

use crate::block_owner::BlockOwner;
use crate::block_roots::block_roots;
use crate::git_hook_name::GitHookName;
use ::repo_state::Vcs;

/// The fork's `isSyncHookInstalled`: some hook in `hooks` in `hooks_dir` holds a block this project owns (a block
/// for another root does not count); false when `hooks_dir` is `None`. `vcs` is asked the working-copy root only
/// for a block that names no root.
pub fn sync_hook_installed_in(
    vcs: &dyn Vcs,
    project_root: &Path,
    hooks_dir: Option<PathBuf>,
    hooks: &[GitHookName],
) -> bool {
    let Some(hooks_dir) = hooks_dir else {
        return false;
    };
    let owner = BlockOwner::new(vcs, project_root);
    hooks.iter().any(|hook| {
        let Ok(bytes) = std::fs::read(hooks_dir.join(hook.as_str())) else {
            return false;
        };
        block_roots(&String::from_utf8_lossy(&bytes)).iter().any(|root| owner.owns(root.as_deref()))
    })
}
