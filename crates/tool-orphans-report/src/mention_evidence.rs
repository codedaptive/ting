//! `MentionEvidence`: a text mention of a guessed symbol's name.

/// The fork's `MentionEvidence`: a line outside the symbol's own span whose text holds its name as a whole word.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MentionEvidence {
    pub path: String,
    pub line: u32,
}
