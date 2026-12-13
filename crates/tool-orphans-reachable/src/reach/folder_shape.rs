//! `FolderShape`: what the asker's folder holds, as `from_outside` reads it.
//!
//! A plain data type, so it has no test; `from_outside_tests.rs` builds it for every row.

/// The asker's folder: whether it is sparse (it holds only part of the repository, server spec rule 3) and whether
/// it is registered over a base that answers for the paths it does not hold (rule 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FolderShape {
    pub sparse: bool,
    pub has_base: bool,
}
