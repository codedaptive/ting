//! `statement_at`: the `ImportStatement` for one import node, given its `from` and `names`.

use super::ImportStatement;
use ::tree_sitter::Node;

/// The statement `node` covers in `content`: `line` is its start row, 1-based, and `text` its whole source slice,
/// visibility and closing `;` or `)` included, across lines.
pub(super) fn statement_at(
    node: Node,
    content: &str,
    from: Option<String>,
    names: Vec<String>,
) -> ImportStatement {
    ImportStatement {
        line: node.start_position().row as u32 + 1,
        text: content[node.byte_range()].to_owned(),
        names,
        from,
    }
}
