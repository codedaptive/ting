//! `ChangedFile`: one file of a diff and its changed lines.

use crate::{ChangeStatus, Hunk, LineRange};

/// One file a diff touched, with the post-image ranges and hunks of its changed lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    /// The file's path.
    pub path: String,
    /// How the file changed.
    pub status: ChangeStatus,
    /// The pre-image path, set only for a rename (or copy).
    pub old_path: Option<String>,
    /// The changed post-image line ranges.
    pub ranges: Vec<LineRange>,
    /// The hunks of the change.
    pub hunks: Vec<Hunk>,
    /// True when git could not read the changed lines, so empty `ranges` mean unknown, not unchanged.
    pub ranges_unread: bool,
}
