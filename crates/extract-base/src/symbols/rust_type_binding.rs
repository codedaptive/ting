//! A scope binds a path head either to a declaration or to an explicit use path.

use ::tree_sitter::Node;

pub(super) enum RustTypeBinding<'tree> {
    Declaration(Node<'tree>),
    Use(Vec<String>),
}
