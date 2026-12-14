//! `NodeDetail`: the columns, language and modifiers a `BlastNode` lacks (fork store.ts `NodeDetail`).

use shared_model::Visibility;

/// What `find_orphans` adds to a `BlastNode` to make an `OrphanNode`, and what the `dynamic` reason reads of a node.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeDetail {
    /// The node's language.
    pub language: String,
    /// The index's start column.
    pub start_column: u32,
    /// The index's end column.
    pub end_column: u32,
    /// The index's visibility, when the extractor recorded one.
    pub visibility: Option<Visibility>,
    /// Whether the index records the node static, when the extractor recorded it.
    pub is_static: Option<bool>,
}
