//! `Dirty`: what a checkpoint says about the uncommitted changes under the project root.

/// The fork's `dirtyHash` (fork 4fdda779 checkpoint.ts:19): a content hash of the uncommitted changes, or null.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dirty {
    /// Clean, outside git, or git failed: printed `none`, as the fork prints a null hash.
    None,
    /// Uncommitted changes exist: the sha256 hex of their paths and contents, printed as it is.
    Hash(String),
}
