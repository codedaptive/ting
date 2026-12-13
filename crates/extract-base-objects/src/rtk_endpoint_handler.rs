//! An endpoint handler prefers queryFn, then query, then the first inline function in an object argument.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn rtk_endpoint_handler<'t>(call: Node<'t>, source: &WalkSource<'_>) -> Option<Node<'t>> {
    let args = call.child_by_field_name("arguments")?;
    for object in args
        .named_children(&mut args.walk())
        .filter(|n| matches!(n.kind(), "object" | "object_expression"))
    {
        let (mut query_fn, mut query, mut first) = (None, None, None);
        for member in object.named_children(&mut object.walk()) {
            let (function, key) = match member.kind() {
                "pair" => (
                    member
                        .child_by_field_name("value")
                        .filter(|n| matches!(n.kind(), "arrow_function" | "function_expression")),
                    member.child_by_field_name("key"),
                ),
                "method_definition" => (Some(member), member.child_by_field_name("name")),
                _ => (None, None),
            };
            let Some(function) = function else {
                continue;
            };
            match key.map(|n| source.node_text(n)).unwrap_or("") {
                "queryFn" => query_fn = Some(function),
                "query" => query = Some(function),
                _ => {}
            }
            if first.is_none() {
                first = Some(function);
            }
        }
        if let Some(function) = query_fn.or(query).or(first) {
            return Some(function);
        }
    }
    None
}
