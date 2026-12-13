//! A method's body is its body field, or else its first `compound_statement` (objc.ts `resolveBody` at 4fdda779):
//! the grammar gives `method_definition` no body field.

use ::tree_sitter::Node;

pub(super) fn objc_resolve_body<'tree>(node: Node<'tree>, field: &str) -> Option<Node<'tree>> {
    node.child_by_field_name(field)
        .or_else(|| node.named_children(&mut node.walk()).find(|c| c.kind() == "compound_statement"))
}
