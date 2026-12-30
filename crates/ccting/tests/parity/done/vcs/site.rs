//! One source line Done 9 found asking, or maybe asking, version control.
use super::SiteKind;

/// A source line holding a version-control site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Site {
    /// The repo-relative path of the file, like `crates/vcs/src/lib.rs`.
    pub path: String,
    /// The 1-based line number.
    pub line: usize,
    /// The line, trimmed.
    pub text: String,
    /// What the line asks.
    pub kind: SiteKind,
}
