//! `remove_sync_hook_in`: take the project's sync block out of the hooks of a given hooks folder.

use std::path::{Path, PathBuf};

use crate::block_owner::BlockOwner;
use crate::block_roots::block_roots;
use crate::is_shell_hook::is_effectively_empty;
use crate::strip_marker_blocks::strip_marker_blocks;
use crate::write_hook::write_hook;
use crate::git_hook_name::GitHookName;
use crate::git_hook_result::GitHookResult;
use ::repo_state::Vcs;

/// The fork's `removeGitSyncHook`: strips only the project's own blocks from each of `hooks` in `hooks_dir`
/// (`None`: not a git repository, skipped); deletes a hook left with nothing but a shebang, and otherwise rewrites
/// the rest of it untouched. `installed` lists the hooks a block was removed from. `vcs` is asked the working-copy
/// root only for a block that names no root.
pub fn remove_sync_hook_in(
    vcs: &dyn Vcs,
    project_root: &Path,
    hooks_dir: Option<PathBuf>,
    hooks: &[GitHookName],
) -> GitHookResult {
    let Some(hooks_dir) = hooks_dir else {
        return GitHookResult { skipped: Some("not a git repository".into()), ..GitHookResult::default() };
    };
    let owner = BlockOwner::new(vcs, project_root);
    let mut result = GitHookResult { hooks_dir: Some(hooks_dir.clone()), ..GitHookResult::default() };
    for &hook in hooks {
        let file = hooks_dir.join(hook.as_str());
        let Ok(bytes) = std::fs::read(&file) else {
            continue;
        };
        let original = String::from_utf8_lossy(&bytes).into_owned();
        if !block_roots(&original).iter().any(|root| owner.owns(root.as_deref())) {
            continue;
        }
        let stripped = strip_marker_blocks(&original, &owner);
        let done = if is_effectively_empty(&stripped) {
            std::fs::remove_file(&file)
        } else {
            write_hook(&file, &format!("{}\n", stripped.trim_end()))
        };
        if done.is_ok() {
            result.installed.push(hook);
        }
    }
    result
}
