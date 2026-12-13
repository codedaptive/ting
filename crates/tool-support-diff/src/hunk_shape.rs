//! `HunkShape`: what was counted over every line of a hunk's body.

/// What `apply_hunks` counted over every line of a hunk's body, whatever the text caps kept. Seeding reads it to
/// set aside blank separators and to recognise a removed separator, so a long hunk, or one after earlier hunks used
/// up the per-file cap, is judged on all its lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HunkShape {
    /// `-` lines in the hunk, kept or dropped.
    pub removed: u32,
    /// Post-image numbers of the added lines that are blank (whitespace only), kept or dropped.
    pub blank_added: Vec<u32>,
    /// True when the hunk removed at least one line and every removed line is blank. False when it removed
    /// nothing: a deletion with no removed line is not a removed separator.
    pub removed_all_blank: bool,
}
