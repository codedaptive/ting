//! The `ParseEncoding` enum: the encoding a source is handed to tree-sitter in.

/// The text encoding a source is handed to tree-sitter in, which decides the units of the tree's positions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseEncoding {
    /// The source's own UTF-8 bytes; tree positions are already UTF-8 bytes.
    Utf8,
    /// UTF-16 code units, the input the fork's web-tree-sitter parses, and the walker's; tree positions count two bytes
    /// per code unit and are mapped back to UTF-8 bytes through an `OffsetMap`.
    Utf16,
}
