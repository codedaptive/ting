//! Call references for the generic walker (f2b04c92 tree-sitter.ts extractCall 5308-6516). A language hook may handle
//! the call itself; either way the caller keeps walking the call's children, so nested calls get their own refs.

use extract_base_context::Walker as _;
use crate::body::extract_ruby_call;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::calls::{function_call_name, method_invocation_name, normalize_call_name};
use crate::context::NativeWalker;
use crate::receivers::is_word_name;

pub fn extract_call(ctx: &mut NativeWalker, node: Node) {
    if ctx.extractor.hooks().extract_call(node, ctx) {
        return;
    }
    let Some(caller) = ctx.node_stack.last().filter(|id| !id.is_empty()).cloned() else {
        return;
    };
    let language = ctx.extractor.language();
    // tree-sitter-ruby names a call's parts `receiver` and `method`, which the shapes below do not read.
    if language == Language::Ruby && matches!(node.kind(), "call" | "method_call") {
        extract_ruby_call(ctx, node);
        return;
    }
    let explicit = node
        .child_by_field_name("name")
        .zip(
            node.child_by_field_name("object")
                .or_else(|| node.child_by_field_name("scope")),
        )
        .filter(|_| {
            matches!(
                node.kind(),
                "method_invocation" | "member_call_expression" | "scoped_call_expression"
            )
        });
    let (name, at) = match explicit {
        Some((name, object)) => (method_invocation_name(name, object, &ctx.walk_source(), language), node),
        None => function_call_name(node, &ctx.walk_source(), language),
    };
    let name = normalize_call_name(name, language);
    if name.is_empty() {
        return;
    }
    // A call through a C++ local bound from `&fn` (each branch assignment counts) calls every recorded target.
    if language == Language::Cpp && is_word_name(&name) {
        let targets = ctx
            .dependencies
            .cpp_fn_ptrs
            .get(&caller)
            .and_then(|locals| locals.get(&name))
            .filter(|targets| !targets.is_empty())
            .cloned();
        if let Some(targets) = targets {
            for target in targets {
                ctx.add_ref(target, EdgeKind::Calls, node);
            }
            return;
        }
    }
    ctx.add_ref(name, EdgeKind::Calls, at);
}
