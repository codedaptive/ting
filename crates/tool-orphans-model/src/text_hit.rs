//! `TextHit`: one line a text search matched (fork orphans.ts `TextHit`).

/// One line a text search matched, by project-relative path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextHit {
    /// The file's project-relative path.
    pub path: String,
    /// The matched line, 1-based.
    pub line: u32,
    /// The matched line as the search reported it (possibly trimmed or cut); read only when the file cannot be.
    pub text: String,
}
