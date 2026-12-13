//! `FileParse`: one file's parse, reduced to what the orphan rules read.

use std::collections::HashMap;

use super::{Decl, LineSpan};

/// One file's parse, reduced to what the orphan rules read, so the tree itself is freed at once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileParse {
    /// The declarations by (0-based row, name), in the order the parse found them.
    pub decls: HashMap<(u32, String), Vec<Decl>>,
    /// The Rust `#[cfg(test)]` inline module ranges, sorted by start line; empty for Swift.
    pub cfg_test: Vec<LineSpan>,
}
