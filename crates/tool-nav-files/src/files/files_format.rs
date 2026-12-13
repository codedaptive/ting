//! `FilesFormat`: how `files` lays out its list.

/// The fork's `format` argument: `tree` (the default), `flat` or `grouped`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilesFormat {
    /// Directories and files as a tree.
    Tree,
    /// One line per file, by path.
    Flat,
    /// Files under their language, the language with most files first.
    Grouped,
}
