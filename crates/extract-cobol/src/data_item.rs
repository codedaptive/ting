//! cobol.ts:178-182: one DATA DIVISION entry as the data walk reads it.

use ::tree_sitter::Node;

/// A `data_description` entry: its syntax, its level number (1 when it has none) and its trimmed entry name.
#[derive(Clone, Copy)]
pub(crate) struct DataItem<'t> {
    pub node: Node<'t>,
    pub level: i64,
    pub name: Option<&'t str>,
}
