//! `nested_repository_below`: the nested repository a path is in, if any.

use std::path::Path;

use super::{classify_nested_repository_vcs, NestedRepository, NestedVerdict};
use ccvcslib::Vcs;

/// The fork's `nestedRepositoryBelow`: `classify_nested_repository_vcs`'s repository when it is nested, or when the
/// version-control system failed only on the index root's side after the path's repository was found nested; `None`
/// otherwise.
pub fn nested_repository_below(vcs: &dyn Vcs, start_path: &Path, index_root: &Path) -> Option<NestedRepository> {
    match classify_nested_repository_vcs(vcs, start_path, index_root) {
        NestedVerdict::Nested(repository) => Some(repository),
        NestedVerdict::Unknown { assumed_nested } => assumed_nested,
        NestedVerdict::NotNested => None,
    }
}
