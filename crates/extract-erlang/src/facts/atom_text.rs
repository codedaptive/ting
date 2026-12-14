//! Atom spelling strips just the paired quoted-atom delimiters, not escapes inside them.

use extract_base_positions::WalkSource;
use ::tree_sitter::Node;

pub(crate) fn atom_text(node: Node, source: &WalkSource<'_>) -> String {
    let text = source.node_text(node);
    text.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')).unwrap_or(text).to_string()
}
