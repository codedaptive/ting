//! `install_sync_hook_in`: install or update the sync block in the hooks of a given hooks folder.

use std::path::{Path, PathBuf};

use crate::block_owner::BlockOwner;
use crate::is_shell_hook::is_effectively_empty;
use crate::is_shell_hook::is_shell_hook;
use crate::marker_block::marker_block;
use crate::root_key::root_key;
use crate::strip_marker_blocks::strip_marker_blocks;
use crate::write_hook::write_hook;
use crate::git_hook_name::GitHookName;
use crate::git_hook_result::GitHookResult;
use ::repo_state::Vcs;

/// The fork's `installGitSyncHook`: writes the project's block into each of `hooks` in `hooks_dir` (`None`: not a
/// git repository, skipped), for when the live watcher is off. Idempotent per project root: an earlier block of the
/// same root is replaced, never duplicated, and other roots' blocks and all user content are kept. The block goes
/// right after the shebang so a user hook that ends in `exit` or `exec` cannot skip it. A hook in another language
/// is left alone and listed as `unsupported`. `vcs` is asked the working-copy root only for a block that names no root.
pub fn install_sync_hook_in(
    vcs: &dyn Vcs,
    project_root: &Path,
    hooks_dir: Option<PathBuf>,
    hooks: &[GitHookName],
) -> GitHookResult {
    // The block names its root on a comment line; a line break in the path would end that comment and run the
    // rest of the path as a command.
    let root = root_key(project_root);
    if root.contains(['\r', '\n']) {
        return skipped(None, "the project path contains a line break");
    }
    let Some(hooks_dir) = hooks_dir else {
        return skipped(None, "not a git repository");
    };
    if std::fs::create_dir_all(&hooks_dir).is_err() {
        return skipped(Some(&hooks_dir), "could not access the git hooks directory");
    }
    let block = marker_block(&root);
    let owner = BlockOwner::new(vcs, project_root);
    let mut result = GitHookResult { hooks_dir: Some(hooks_dir.clone()), ..GitHookResult::default() };
    for &hook in hooks {
        let file = hooks_dir.join(hook.as_str());
        let mut content = format!("#!/bin/sh\n{block}\n");
        if file.exists() {
            let existing = String::from_utf8_lossy(&std::fs::read(&file).unwrap_or_default()).into_owned();
            if !is_shell_hook(&existing) {
                result.unsupported.push(hook);
                continue;
            }
            let stripped = strip_marker_blocks(&existing, &owner);
            let base = stripped.trim_end();
            if !is_effectively_empty(base) {
                let (shebang, rest) = match base.split_once('\n') {
                    Some((first, rest)) if first.starts_with("#!") => (Some(first), rest),
                    None if base.starts_with("#!") => (Some(base), ""),
                    _ => (None, base),
                };
                let shebang = shebang.map(|s| format!("{s}\n")).unwrap_or_default();
                content = format!("{shebang}{block}\n\n{}\n", drop_leading_blank_lines(rest));
            }
        }
        if write_hook(&file, &content).is_err() {
            result.skipped = Some(format!("could not write the git hook {}", hook.as_str()));
            return result;
        }
        result.installed.push(hook);
    }
    result
}

fn skipped(hooks_dir: Option<&Path>, why: &str) -> GitHookResult {
    GitHookResult { hooks_dir: hooks_dir.map(Path::to_path_buf), skipped: Some(why.to_string()), ..GitHookResult::default() }
}

/// The fork's `replace(/^\s*\n/, '')`: the leading whitespace through its last line break.
fn drop_leading_blank_lines(text: &str) -> &str {
    let lead = text.len() - text.trim_start().len();
    match text[..lead].rfind('\n') {
        Some(at) => &text[at + 1..],
        None => text,
    }
}
