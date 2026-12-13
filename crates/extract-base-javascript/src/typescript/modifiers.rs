use ::tree_sitter::Node;

/// Whether the node has an `async` keyword child.
pub(crate) fn has_async_child(node: Node) -> bool {
    node.children(&mut node.walk()).any(|child| child.kind() == "async")
}

/// A class member's own `static` keyword, never a member named `static()`.
pub(crate) fn has_static_modifier(node: Node) -> bool {
    node.children(&mut node.walk()).any(|child| child.kind() == "static")
}

/// A `lexical_declaration` written with `const`; `let`, and `var` (a `variable_declaration`), are not.
pub(crate) fn is_const_declaration(node: Node) -> bool {
    node.kind() == "lexical_declaration" && node.children(&mut node.walk()).any(|child| child.kind() == "const")
}
