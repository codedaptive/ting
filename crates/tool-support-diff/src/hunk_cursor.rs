//! `HunkCursor`: where `apply_hunks`'s walk of a patch is.

/// Where `apply_hunks`'s walk of a patch is: the file whose hunks are read and what the open hunk has still to
/// deliver.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct HunkCursor {
    /// Index in `files` of the file whose hunks are read; `None` for a path not in `files` or `+++ /dev/null`.
    pub(crate) file: Option<usize>,
    /// True while the open hunk is recorded, as the last of `file`'s hunks.
    pub(crate) recording: bool,
    /// True once the open hunk has removed a line that is not blank.
    pub(crate) removed_non_blank: bool,
    /// Pre-image lines the open hunk has still to deliver.
    pub(crate) old_left: u32,
    /// Post-image lines the open hunk has still to deliver.
    pub(crate) new_left: u32,
    /// Post-image number of the open hunk's next `+` line.
    pub(crate) next: u32,
    /// Lines kept or dropped so far for the current file, against the per-file text cap.
    pub(crate) kept: u32,
}
