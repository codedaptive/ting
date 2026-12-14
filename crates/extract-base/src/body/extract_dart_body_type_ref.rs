//! A type a Dart body names is the function's dependency (f2b04c92 tree-sitter.ts:7614-7631, #2327).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::syntax::{dart_misparsed_generic_call, is_dart_type_name};

/// A local's declared type, a generic argument (`context.read<Report>()`, and `ref.read<Report>(p)` when the
/// grammar read that call as comparisons), a cast or a type test: a `references` ref where the type is written.
pub(crate) fn extract_dart_body_type_ref(ctx: &mut NativeWalker, node: Node) {
    let type_node = match node.kind() {
        "type_identifier" => Some(node),
        "relational_operator" => dart_misparsed_generic_call(node, &ctx.walk_source()).map(|(_, type_name)| type_name),
        _ => None,
    };
    let Some(type_node) = type_node.filter(|t| is_dart_type_name(*t, &ctx.walk_source())) else {
        return;
    };
    if ctx.node_stack.last().is_some_and(|id| !id.is_empty()) {
        ctx.add_ref(
            ctx.walk_source().node_text(type_node).to_string(),
            EdgeKind::References,
            type_node,
        );
    }
}
