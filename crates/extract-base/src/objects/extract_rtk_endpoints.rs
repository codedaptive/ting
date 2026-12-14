//! RTK builder dispatches become endpoint functions, spanning their handler or config-only call.

use extract_base_context::Walker as _;
use crate::objects::rtk_endpoint_handler;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::extract_callable;

pub(crate) fn extract_rtk_endpoints(ctx: &mut NativeWalker, object: Node) {
    for member in object.named_children(&mut object.walk()).filter(|n| n.kind() == "pair") {
        let (Some(key), Some(value)) = (
            member.child_by_field_name("key"),
            member.child_by_field_name("value").filter(|n| n.kind() == "call_expression"),
        ) else {
            continue;
        };
        let Some(callee) = value
            .child_by_field_name("function")
            .filter(|n| n.kind() == "member_expression")
        else {
            continue;
        };
        let method = ctx
            .walk_source()
            .node_text(callee.child_by_field_name("property").unwrap_or(callee));
        if !matches!(method, "query" | "mutation" | "infiniteQuery") {
            continue;
        }
        if let Some(handler) = rtk_endpoint_handler(value, &ctx.walk_source()) {
            extract_callable(ctx, handler, NodeKind::Function, Some(key));
            continue;
        }
        let name = ctx
            .walk_source()
            .node_text(key)
            .trim_start_matches(['\'', '"', '`'])
            .trim_end_matches(['\'', '"', '`']);
        let Some(index) = ctx.create_node(
            NodeKind::Function,
            name,
            value,
            NodeExtra {
                signature: Some(String::from_utf16_lossy(
                    &ctx.walk_source().node_text(value).encode_utf16().take(80).collect::<Vec<_>>(),
                )),
                ..Default::default()
            },
        ) else {
            continue;
        };
        let stack = ctx.node_stack.clone();
        ctx.push_scope(ctx.result.nodes[index].id.clone());
        ctx.visit_function_body(value, "");
        ctx.node_stack = stack;
    }
}
