//! Shared index selection with an injected version-control system for the repository boundary check.

use vcs_worktree::{canonical_with_missing_tail, root_by_stat};
use repo_state_worktrees::classify_nested_repository_vcs;
use repo_state_worktrees::NestedVerdict;
use super::nearest_index_root_in;
use std::path::{Path, PathBuf};

/// Selection with the version-control system used for the nested-repository check injected: production
/// passes `default_vcs()`; tests pass `default_vcs()` against real repository fixtures. Both index picks look
/// for an index initialized in the data folder `folder` names (`nearest_index_root_in`).
pub(crate) fn select_index_root_with_git(
    vcs: &dyn ::ccvcslib::Vcs,
    project_path: &Path,
    has_builder: bool,
    folder: Option<&str>,
) -> Option<PathBuf> {
    let real = canonical_with_missing_tail(project_path);
    let mut candidate = nearest_index_root_in(&real, folder)?;
    if let Some(git_root) = root_by_stat(vcs, &real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            candidate = nearest_index_root_in(&git_root, folder)?;
        }
        if has_builder && git_root != candidate && git_root.starts_with(&candidate) {
            return match classify_nested_repository_vcs(vcs, &real, &candidate) {
                NestedVerdict::NotNested => Some(candidate),
                NestedVerdict::Nested(_) | NestedVerdict::Unknown { .. } => None,
            };
        }
    }
    Some(candidate)
}
