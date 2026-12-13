//! All-shorthand returned objects are not inline action maps.

use ::tree_sitter::Node;

pub(crate) fn object_has_inline_functions(object: Node) -> bool {
    object.named_children(&mut object.walk()).any(|n| {
        n.kind() == "method_definition"
            || (n.kind() == "pair"
                && n.child_by_field_name("value")
                    .is_some_and(|n| matches!(n.kind(), "arrow_function" | "function_expression")))
    })
}
