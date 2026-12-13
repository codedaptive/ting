//! `NestedRepository`: a git repository of its own below an index root.

use std::path::PathBuf;

/// The fork's `NestedRepository`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedRepository {
    /// The nested repository's working-tree root.
    pub root: PathBuf,
    /// `root` relative to the index root, `/`-separated: the prefix its files carry in that index.
    pub rel_path: String,
}
