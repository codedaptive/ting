//! `NestedVerdict`: `classify_nested_repository_vcs`'s answer.

use super::NestedRepository;

/// The fork's `NestedVerdict`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestedVerdict {
    /// The path is in a different repository strictly below the index root (or the index root is in no repository,
    /// so its index cannot be the repository's own).
    Nested(NestedRepository),
    /// The path's repository is the index root or above it, or a linked worktree of the index root's own repository.
    NotNested,
    /// The version-control system did not answer. `assumed_nested` is set only when the path's repository was found
    /// nested and it failed on the index root's side: `nested_repository_below` keeps returning it, a caller that
    /// must not guess ignores it.
    Unknown { assumed_nested: Option<NestedRepository> },
}
