//! `LineSpan`: a range of lines in one file.

/// A range of 1-based lines, both ends inclusive: a Rust `#[cfg(test)]` module from its attribute's line to its
/// closing brace's line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineSpan {
    /// The first line.
    pub start: u32,
    /// The last line.
    pub end: u32,
}
