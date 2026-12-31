use super::nearest_built_root;
use ::repo_state::classify_nested_repository_vcs;
use ::repo_state::NestedVerdict;
use ::shared::git::{canonical_with_missing_tail, git_root_by_stat};
use std::path::{Path, PathBuf};

pub(crate) fn select_index_root_with_git(
    vcs: &dyn ::repo_state::Vcs,
    project_path: &Path,
    has_builder: bool,
    built: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let real = canonical_with_missing_tail(project_path);
    let mut candidate = nearest_built_root(&real, built)?;
    if let Some(git_root) = git_root_by_stat(&real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            candidate = nearest_built_root(&git_root, built)?;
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
