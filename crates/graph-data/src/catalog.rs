use shared_model::{Language, NodeKind};

/// The columns of one `nodes` row that name search filters and ranks by, with the row's `row_id`, which equals its
/// SQLite rowid. Rows are read in `row_id` order: the order the stored rows were inserted (an upsert does not move a
/// row), which a search uses to break ties between equal scores, as the fork's FTS5 rowid order does. A node stored
/// again under its id (an upsert) keeps its `row_id`; a node deleted with its file and written again gets the next
/// number above the highest still stored, as SQLite's rowid does, which equals its old number when no row stored now
/// holds a higher one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogNode {
    /// The row's `nodes.row_id`, equal to its SQLite rowid: positive and unique among stored rows. It is one above
    /// the highest `row_id` stored when the row was inserted, so it is higher than every row still stored that was
    /// inserted before it, and it can repeat the number of a row deleted earlier.
    pub row_id: i64,
    /// The node's id.
    pub id: String,
    /// The node's name.
    pub name: String,
    /// The node's qualified name.
    pub qualified_name: String,
    /// The node's kind.
    pub kind: NodeKind,
    /// The node's language.
    pub language: Language,
    /// The file the node is in.
    pub file_path: String,
}
