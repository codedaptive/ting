//! `last_segment`: the last path segment of a called name, as SPEC rule 64's defer and spawn reasons match it.

use super::node_text::node_text;
use ::tree_sitter::Node;

/// The last segment of `callee`, a call's function or a macro's name: `spawn` for Rust `spawn`, `tokio::spawn`,
/// `rt.spawn` or `spawn::<T>`, and for Python `spawn` or `pool.spawn`; `None` for any other callee form.
pub(super) fn last_segment<'c>(callee: Node, content: &'c str) -> Option<&'c str> {
    let segment = match callee.kind() {
        "identifier" => return Some(node_text(callee, content)),
        "generic_function" => return last_segment(callee.child_by_field_name("function")?, content),
        "scoped_identifier" => callee.child_by_field_name("name"),
        "field_expression" => callee.child_by_field_name("field"),
        "attribute" => callee.child_by_field_name("attribute"),
        _ => None,
    };
    segment.map(|node| node_text(node, content))
}
