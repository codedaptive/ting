//! `ChangedSet`: the files a diff touched and the comparison they were read from.

use crate::ChangedFile;

/// The files a diff touched, and which two sides were compared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedSet {
    /// The comparison in words: `<base>...HEAD`, `<base>...HEAD plus uncommitted changes`, `working tree vs HEAD`
    /// or `HEAD~1...HEAD`.
    pub basis: String,
    /// The changed files, in the version-control system's order.
    pub files: Vec<ChangedFile>,
}
