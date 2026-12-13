//! Whether discovery would index a path and why it might skip it.

/// Whether discovery would index a path, and for a no, why. `would_index` and `would_index_all` give it; its
/// `Display` text is the plain words a tool or `changed` shows to a user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexAnswer {
    /// The scan of the root lists the path, or lists the same file under another case's spelling: discovery indexes it.
    Indexed,
    /// The path is not under the root by the root's raw spelling, nor under any ancestor naming the same folder.
    OutsideRoot,
    /// Under the root, not listed by the scan, and nothing exists at the path (a broken symlink the scan does not list
    /// counts as missing; on a git root a tracked one is listed and answers `Indexed`).
    Missing,
    /// Under the root, not listed by the scan, and the path (after symlinks) is not a regular file: a folder, the root
    /// itself included.
    NotAFile,
    /// A file the scan does not list that the project's `exclude` patterns match.
    Excluded,
    /// A source file the scan does not list and `exclude` does not match: a `.gitignore`, a built-in default, an
    /// embedded repo's own rules, the walk never entering a `.git` or index folder, the walk entering each real
    /// folder once (a second symlinked path to it is not listed), or git not listing it kept it out.
    Ignored,
    /// A file the scan does not list, not excluded, that `is_source_file` rejects: not a language Ting parses.
    NotSource,
}
