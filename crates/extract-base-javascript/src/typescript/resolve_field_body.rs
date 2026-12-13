//! resolveBody for class fields, fork 4fdda779 languages/typescript.ts:213-241 and javascript.ts:33-60.

use super::callable_field_value::callable_field_value;
use ::tree_sitter::Node;

/// The `field` body of a function-valued class field's arrow function or function expression, direct or
/// wrapped in a call's arguments; `None` for any other node.
pub(crate) fn resolve_field_body<'a>(node: Node<'a>, field: &str) -> Option<Node<'a>> {
    callable_field_value(node)?.child_by_field_name(field)
}
