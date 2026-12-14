//! Calls, constructions, Kotlin infix calls and hook-named bare calls in a body (f2b04c92 tree-sitter.ts:7499-7529).

use extract_base_context::Walker as _;
use crate::body::{extract_call, extract_kotlin_infix_call};
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::symbols::{
    extract_anonymous_class, extract_instantiation, is_instantiation, is_vbnet_constructor_shaped_array_creation,
};

/// Links what `node` calls or constructs. True when a construction's anonymous class body (`new T() { … }`) was
/// extracted as a class, which walks that body itself.
pub(crate) fn extract_body_calls(ctx: &mut NativeWalker, node: Node) -> bool {
    let extractor = ctx.extractor;
    let kind = node.kind();
    if extractor.call_types().contains(&kind) {
        extract_call(ctx, node);
    } else if is_instantiation(kind, extractor) || is_vbnet_constructor_shaped_array_creation(node, extractor.language()) {
        extract_instantiation(ctx, node);
        return extract_anonymous_class(ctx, node);
    } else if extractor.language() == Language::Kotlin && kind == "infix_expression" {
        extract_kotlin_infix_call(ctx, node);
    } else if let Some(name) = extractor.hooks().bare_call(node, &ctx.walk_source()) {
        if ctx.node_stack.last().is_some_and(|id| !id.is_empty()) {
            ctx.add_ref(name, EdgeKind::Calls, node);
        }
    }
    false
}
