//! `OrphanNode`: a node with the position and language the orphan rules read (fork store.ts `OrphanNode`).

/// A node as the orphan rules read it: its span by line and column (the own-span test) and its language (the
/// attribute rules, the same-language rule and the Swift grouping).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrphanNode {
    /// The node's id in the index.
    pub id: String,
    /// The node's name.
    pub name: String,
    /// The node's kind.
    pub kind: String,
    /// The project-relative path of its file.
    pub path: String,
    /// First line, 1-based.
    pub start_line: u32,
    /// Last line, 1-based, inclusive.
    pub end_line: u32,
    /// The index's start column (UTF-16 code units, 0-based).
    pub start_column: u32,
    /// The index's end column (UTF-16 code units, 0-based).
    pub end_column: u32,
    /// The node's language as the index records it.
    pub language: String,
}
