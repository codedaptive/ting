//! `FileOutline`: what the Pascal scope lookups need of one file's nodes.

use shared_model::Node;

/// A file's classes, its Pascal `uses` imports by line then column, and how far its own routines are indented at
/// most (`u32::MAX`, any, in a file with a module node) (the fork's `outlineOf`, pascal-scope.ts:817-838). `headed`
/// says whether a Pascal module node (the `unit` header) is among its nodes (pascal-scope.ts:982-987).
#[derive(Debug, Clone, PartialEq)]
pub struct FileOutline {
    pub classes: Vec<Node>,
    pub imports: Vec<Node>,
    pub routine_column: u32,
    pub headed: bool,
}
