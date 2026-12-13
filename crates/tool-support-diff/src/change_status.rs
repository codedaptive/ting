//! `ChangeStatus`: how a file changed in a diff.

/// How a file changed between the two sides of a diff.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeStatus {
    /// The file is new.
    Added,
    /// The file's content changed in place.
    Modified,
    /// The file was removed.
    Deleted,
    /// The file moved from another path.
    Renamed,
}
