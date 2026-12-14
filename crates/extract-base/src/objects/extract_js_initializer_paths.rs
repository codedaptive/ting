//! Separately extracted object/store members suppress the whole initializer execution pass.

use extract_base_context::Walker as _;
use crate::objects::{
    extract_object_literal_functions, extract_object_members, extract_pinia_setup_body, extract_rtk_endpoints,
    find_initializer_returned_object, find_pinia_setup_fn, find_rtk_endpoints_object, find_vue_store_collection_objects,
    is_exported_later, looks_like_vue_store_file, object_has_inline_functions,
};
use ::tree_sitter::Node;
use crate::context::{ExtractedNodeIndex, NativeWalker, WalkedSyntaxIds};

pub fn extract_js_initializer_paths(
    ctx: &mut NativeWalker,
    value: Node,
    name: &str,
    index: Option<ExtractedNodeIndex>,
    exported: bool,
    walked: &mut WalkedSyntaxIds,
) {
    if let Some(object) = index.and_then(|_| ctx.owned_object_value(value)) {
        if let Some(index) = index {
            extract_object_members(ctx, object, &ctx.result.nodes[index].id.clone(), true, false);
        }
        walked.insert(object.id());
        return;
    }
    let object = match value.kind() {
        "object" | "object_expression" => Some(value),
        "call_expression" => find_initializer_returned_object(value, 0),
        _ => None,
    };
    let extract_methods = (exported || is_exported_later(ctx, name)) && object.is_some_and(object_has_inline_functions);
    let (rtk, pinia) = if value.kind() == "call_expression" {
        (
            find_rtk_endpoints_object(value, &ctx.walk_source()),
            find_pinia_setup_fn(value, &ctx.walk_source()),
        )
    } else {
        (None, None)
    };
    let mut collections = if matches!(value.kind(), "call_expression" | "new_expression") {
        find_vue_store_collection_objects(value, &ctx.walk_source())
    } else {
        Vec::new()
    };
    if !extract_methods && matches!(name, "actions" | "mutations" | "getters") && looks_like_vue_store_file(ctx) {
        collections.extend(object);
    }
    if !extract_methods && rtk.is_none() && pinia.is_none() && collections.is_empty() {
        let stack = ctx.node_stack.clone();
        if let Some(index) = index {
            ctx.push_scope(ctx.result.nodes[index].id.clone());
        }
        ctx.visit_function_body(value, "");
        ctx.node_stack = stack;
        if index.is_some() {
            walked.insert(value.id());
        }
    }
    if extract_methods {
        if let Some(object) = object {
            extract_object_literal_functions(ctx, object);
        }
    }
    if let Some(rtk) = rtk {
        extract_rtk_endpoints(ctx, rtk);
    }
    if let Some(pinia) = pinia {
        extract_pinia_setup_body(ctx, pinia);
    }
    for collection in collections {
        extract_object_literal_functions(ctx, collection);
    }
}
