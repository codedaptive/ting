//! `LineRange`: an inclusive post-image line span of a diff.

/// An inclusive post-image line span, 1-based except for a deletion at the top of the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineRange {
    /// First line of the span.
    pub start: u32,
    /// Last line of the span, inclusive.
    pub end: u32,
    /// True for a pure deletion, where `start` = `end` is the line before the gap (0 at the top).
    pub deletion: bool,
}
