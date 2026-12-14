//! Exported initializer and store collections expose function-valued pairs and method shorthand.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::calls::curried_wrapper_bound_name;
use crate::context::NativeWalker;
use crate::symbols::extract_callable;

pub(crate) fn extract_object_literal_functions(ctx: &mut NativeWalker, object: Node) {
    for member in object.named_children(&mut object.walk()) {
        match member.kind() {
            "method_definition" => {
                if let Some(key) = member.child_by_field_name("name") {
                    extract_callable(ctx, member, NodeKind::Function, Some(key));
                }
            }
            "pair" => {
                let (Some(key), Some(value)) = (member.child_by_field_name("key"), member.child_by_field_name("value")) else {
                    continue;
                };
                if matches!(value.kind(), "arrow_function" | "function_expression") {
                    extract_callable(ctx, value, NodeKind::Function, Some(key));
                    continue;
                }
                if value.kind() != "call_expression" {
                    continue;
                }
                if let Some(function) = value.child_by_field_name("arguments").and_then(|n| n.named_child(0)) {
                    if let Some(bound) = curried_wrapper_bound_name(function, &ctx.walk_source(), ctx.extractor.language()) {
                        extract_callable(ctx, function, NodeKind::Function, Some(bound));
                    }
                }
            }
            _ => {}
        }
    }
}
