//! A function-valued Lua assignment is named by its binding, not its anonymous function syntax.

use extract_base_context::Walker as _;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::positions::WalkSource;

pub(crate) fn extract_lua_function_value(
    ctx: &mut NativeWalker,
    node: Node,
    name: &str,
    receiver: Option<&str>,
    docstring: Option<String>,
) {
    // As-written text, sliced at parsed-text UTF-8 offsets: right where pre_parse keeps UTF-8 lengths.
    let source = WalkSource {
        text: if ctx.extractor.options().signature_as_written {
            ctx.source_as_written
        } else {
            ctx.source
        },
        layer: ctx.layer,
    };
    let Some(index) = ctx.create_node(
        if receiver.is_some() {
            NodeKind::Method
        } else {
            NodeKind::Function
        },
        name,
        node,
        NodeExtra {
            docstring,
            signature: ctx.extractor.metadata().signature(node, &source),
            qualified_name: receiver.map(|receiver| format!("{receiver}::{name}")),
            is_exported: if receiver.is_none() {
                ctx.extractor.metadata().is_exported(node, &ctx.walk_source())
            } else {
                None
            },
            ..Default::default()
        },
    ) else {
        return;
    };
    let stack = ctx.node_stack.clone();
    ctx.push_scope(ctx.result.nodes[index].id.clone());
    if let Some(body) = node.child_by_field_name(ctx.extractor.body_field()) {
        ctx.visit_function_body(body, "");
    }
    ctx.node_stack = stack;
}
