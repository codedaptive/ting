use super::admit::Admit;
use super::nearest_index_root_probed::nearest_index_root_probed;
use ::repo_state::classify_nested_repository_vcs;
use ::repo_state::NestedVerdict;
use ::shared::git::{canonical_with_missing_tail, git_root_by_stat};
use std::path::{Path, PathBuf};

pub(crate) fn select_index_root_probed(
    vcs: &dyn ::repo_state::Vcs,
    project_path: &Path,
    has_builder: bool,
    admits: &dyn Fn(&Path) -> Admit,
) -> Result<Option<PathBuf>, PathBuf> {
    let real = canonical_with_missing_tail(project_path);
    let Some(mut candidate) = nearest_index_root_probed(&real, admits)? else {
        return Ok(None);
    };
    if let Some(git_root) = git_root_by_stat(&real) {
        if candidate != git_root && candidate.starts_with(&git_root) {
            let Some(rewalked) = nearest_index_root_probed(&git_root, admits)? else {
                return Ok(None);
            };
            candidate = rewalked;
        }
        if has_builder && git_root != candidate && git_root.starts_with(&candidate) {
            return Ok(match classify_nested_repository_vcs(vcs, &real, &candidate) {
                NestedVerdict::NotNested => Some(candidate),
                NestedVerdict::Nested(_) | NestedVerdict::Unknown { .. } => None,
            });
        }
    }
    Ok(Some(candidate))
}
