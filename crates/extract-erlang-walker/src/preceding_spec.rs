//! Use the adjacent spec if its name matches and it has a matching arity or no type signatures, skipping comments.

use super::{atom_text, named_arg_count};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

pub(crate) fn preceding_spec<'a>(node: Node<'a>, name: &str, arity: usize, source: &WalkSource<'_>) -> Option<Node<'a>> {
    let mut previous = node.prev_named_sibling();
    while previous.is_some_and(|n| n.kind() == "comment") {
        previous = previous.and_then(|n| n.prev_named_sibling());
    }
    let spec = previous.filter(|n| n.kind() == "spec")?;
    if !spec.child_by_field_name("fun").is_some_and(|n| atom_text(n, source) == name) {
        return None;
    }
    let mut cursor = spec.walk();
    let signatures: Vec<_> = spec.named_children(&mut cursor).filter(|n| n.kind() == "type_sig").collect();
    if signatures.is_empty() || signatures.iter().any(|n| named_arg_count(n.child_by_field_name("args")) == arity) {
        Some(spec)
    } else {
        None
    }
}
