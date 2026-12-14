//! Returned objects are direct arrow bodies or top-level block returns, with parenthesis-only unwrapping.

use ::tree_sitter::Node;

pub(crate) fn function_returned_object(function: Node) -> Option<Node> {
    let body = function.child_by_field_name("body")?;
    if let Some(object) = as_object(body) {
        return Some(object);
    }
    if body.kind() != "statement_block" {
        return None;
    }
    for statement in body
        .named_children(&mut body.walk())
        .filter(|n| n.kind() == "return_statement")
    {
        for child in statement.named_children(&mut statement.walk()) {
            if let Some(object) = as_object(child) {
                return Some(object);
            }
        }
    }
    None
}

fn as_object(node: Node) -> Option<Node> {
    stack_guard!();
    if matches!(node.kind(), "object" | "object_expression") {
        return Some(node);
    }
    if node.kind() == "parenthesized_expression" {
        for child in node.named_children(&mut node.walk()) {
            if let Some(object) = as_object(child) {
                return Some(object);
            }
        }
    }
    None
}
