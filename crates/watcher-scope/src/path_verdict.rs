//! `PathVerdict`: what one changed path means to the watcher.

/// `EventFilter::classify`'s answer for a root-relative file path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathVerdict {
    /// Out of scope (always ignored, or ignored by the scope rules): dropped.
    Ignored,
    /// A file the scope is built from (`ccting.json`, a `.gitignore` in scope, `.git/info/exclude`): the scope is
    /// rebuilt and the tree rescanned.
    ScopeFile,
    /// In scope but not a source file: dropped, unless it is gone (it may have been a folder).
    NonSource,
    /// A source file: part of the change set.
    Source,
}
