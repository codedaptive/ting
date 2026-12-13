//! `Hunk`: one hunk of a file's diff.

use crate::{HunkLine, HunkShape, LineRange};

/// A hunk's post-image range, the text kept for it, and how many lines the caps dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hunk {
    /// The hunk's post-image line range.
    pub range: LineRange,
    /// The edited lines the text caps kept.
    pub lines: Vec<HunkLine>,
    /// How many edited lines the text caps dropped.
    pub dropped: u32,
    /// What `apply_hunks` counted over every line of the body; `None` for a hunk built by hand.
    pub shape: Option<HunkShape>,
}
