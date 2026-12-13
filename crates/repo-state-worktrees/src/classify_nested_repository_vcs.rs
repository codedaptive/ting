//! `classify_nested_repository_vcs`: whether a path is in a different repository nested below an index root.

use std::path::{Component, Path};

use super::common_dir_answer::CommonDirAnswer;
use super::same_directory::same_directory;
use super::{git_common_dir, git_worktree_root, NestedRepository, NestedVerdict};
use ::shared::git::canonical_path;
use ::shared::git::nearest_existing_directory;
use crate::Vcs;

/// The fork's `classifyNestedRepository`. The up-walk to the nearest index crosses a nested repository's boundary
/// (an embedded clone, a submodule, a gitignored checkout) without noticing, so a caller asks this before answering
/// for such a path from the ancestor's index. A file, or a sub-path that does not exist yet, belongs to the
/// repository of its nearest existing folder.
pub fn classify_nested_repository_vcs(vcs: &dyn Vcs, start_path: &Path, index_root: &Path) -> NestedVerdict {
    let unknown = NestedVerdict::Unknown { assumed_nested: None };
    let Some(dir) = nearest_existing_directory(start_path) else {
        return unknown;
    };
    let Some(repo_root) = git_worktree_root(vcs, &dir) else {
        return unknown;
    };
    let index_real = canonical_path(index_root);
    let Ok(rel) = repo_root.strip_prefix(&index_real) else {
        return NestedVerdict::NotNested;
    };
    if rel.as_os_str().is_empty() {
        return NestedVerdict::NotNested;
    }
    let Some(repo_common) = git_common_dir(vcs, &repo_root) else {
        return unknown;
    };
    let rel_path = rel.components().filter_map(normal).collect::<Vec<_>>().join("/");
    let repository = NestedRepository { root: repo_root, rel_path };
    match CommonDirAnswer::of(vcs, &index_real) {
        CommonDirAnswer::Failed => NestedVerdict::Unknown { assumed_nested: Some(repository) },
        CommonDirAnswer::Dir(index_common) if same_directory(&repo_common, &index_common) => NestedVerdict::NotNested,
        _ => NestedVerdict::Nested(repository),
    }
}

fn normal(c: Component<'_>) -> Option<String> {
    match c {
        Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
        _ => None,
    }
}
