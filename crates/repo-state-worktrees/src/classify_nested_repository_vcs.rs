//! `classify_nested_repository_vcs`: whether a path is in a different repository nested below an index root.

use std::path::{Component, Path};

use vcs_worktree::working_copy_root;
use super::same_directory::same_directory;
use super::{NestedRepository, NestedVerdict};
use ::shared_paths::canonical_path;
use ccvcslib::{Vcs, VcsError};

/// The fork's `classifyNestedRepository`. The up-walk to the nearest index crosses a nested repository's boundary
/// (an embedded clone, a submodule, a gitignored checkout) without noticing, so a caller asks this before answering
/// for such a path from the ancestor's index. A file, or a sub-path that does not exist yet, belongs to the
/// repository of its nearest existing folder.
pub fn classify_nested_repository_vcs(vcs: &dyn Vcs, start_path: &Path, index_root: &Path) -> NestedVerdict {
    let unknown = NestedVerdict::Unknown { assumed_nested: None };
    let Some(repo_root) = working_copy_root(vcs, start_path) else {
        return unknown;
    };
    let index_real = canonical_path(index_root);
    let Ok(rel) = repo_root.strip_prefix(&index_real) else {
        return NestedVerdict::NotNested;
    };
    if rel.as_os_str().is_empty() {
        return NestedVerdict::NotNested;
    }
    let Ok(repo_common) = vcs.shared_store(&repo_root) else {
        return unknown;
    };
    let rel_path = rel.components().filter_map(normal).collect::<Vec<_>>().join("/");
    let repository = NestedRepository { root: repo_root, rel_path };
    match vcs.shared_store(&index_real) {
        Err(VcsError::NotAWorkingCopy) => NestedVerdict::Nested(repository),
        Err(_) => NestedVerdict::Unknown { assumed_nested: Some(repository) },
        Ok(index_common) if same_directory(&repo_common, &index_common) => NestedVerdict::NotNested,
        Ok(_) => NestedVerdict::Nested(repository),
    }
}

fn normal(c: Component<'_>) -> Option<String> {
    match c {
        Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
        _ => None,
    }
}
