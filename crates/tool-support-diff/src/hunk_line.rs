//! `HunkLine`: one edited line of a hunk.

/// One edited line of a hunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HunkLine {
    /// The line's post-image number; `None` for a `-` line.
    pub n: Option<u32>,
    /// `'+'` for an added line, `'-'` for a removed one.
    pub sign: char,
    /// The line's text.
    pub text: String,
}
