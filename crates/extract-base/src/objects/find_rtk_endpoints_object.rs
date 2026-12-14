//! Only RTK entry-point calls and an endpoints function can expose the endpoint-definition object.

use crate::objects::{function_returned_object, store_callee_name};
use ::tree_sitter::Node;
use crate::positions::WalkSource;

pub(crate) fn find_rtk_endpoints_object<'t>(call: Node<'t>, source: &WalkSource<'_>) -> Option<Node<'t>> {
    if !matches!(
        store_callee_name(call.child_by_field_name("function")?, *source),
        "createApi" | "injectEndpoints"
    ) {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    for object in args
        .named_children(&mut args.walk())
        .filter(|n| matches!(n.kind(), "object" | "object_expression"))
    {
        for member in object.named_children(&mut object.walk()) {
            match member.kind() {
                "pair" => {
                    let Some(key) = member.child_by_field_name("key") else {
                        continue;
                    };
                    if source.node_text(key) != "endpoints" {
                        continue;
                    }
                    if let Some(function) = member
                        .child_by_field_name("value")
                        .filter(|n| matches!(n.kind(), "arrow_function" | "function_expression"))
                    {
                        return function_returned_object(function);
                    }
                }
                "method_definition" => {
                    if member
                        .child_by_field_name("name")
                        .is_some_and(|n| source.node_text(n) == "endpoints")
                    {
                        return function_returned_object(member);
                    }
                }
                _ => {}
            }
        }
    }
    None
}
