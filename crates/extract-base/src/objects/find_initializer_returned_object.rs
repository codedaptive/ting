//! Search initializer call arguments in source order through four wrapper levels.

use crate::objects::function_returned_object;
use ::tree_sitter::Node;

pub(crate) fn find_initializer_returned_object(call: Node, depth: usize) -> Option<Node> {
    if depth > 4 {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    for arg in args.named_children(&mut args.walk()) {
        let object = match arg.kind() {
            "arrow_function" | "function_expression" => function_returned_object(arg),
            "call_expression" => find_initializer_returned_object(arg, depth + 1),
            _ => None,
        };
        if object.is_some() {
            return object;
        }
    }
    None
}
