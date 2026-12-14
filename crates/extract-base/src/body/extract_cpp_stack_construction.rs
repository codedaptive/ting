//! Instantiation and constructor calls of a C++ stack declaration in a body (f2b04c92 tree-sitter.ts:7531-7565).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::calls::cpp_stack_constructions;
use crate::context::NativeWalker;
use crate::cppmacro::strip_cpp_template_args;
use crate::symbols::extract_instantiation;

/// An initialized declaration instantiates its type, as `new T(...)` does. Each constructed object calls the
/// constructor by its argument count (`ns::T::T/1`), so the resolver can pick the overload: a type is no callee.
/// The declaration's children are still walked, so an argument's call keeps its own ref after these.
pub(crate) fn extract_cpp_stack_construction(ctx: &mut NativeWalker, node: Node) {
    let (instantiates, arities) = cpp_stack_constructions(node, &ctx.walk_source());
    if instantiates {
        extract_instantiation(ctx, node);
    }
    let Some(class_type) = node.child_by_field_name("type").filter(|_| !arities.is_empty()) else {
        return;
    };
    if ctx.node_stack.last().is_none_or(|id| id.is_empty()) {
        return;
    }
    let class_name = strip_cpp_template_args(ctx.walk_source().node_text(class_type));
    let Some(name) = class_name.split("::").filter(|s| !s.is_empty()).last().map(str::to_string) else {
        return;
    };
    for arity in arities {
        ctx.add_ref(format!("{class_name}::{name}/{arity}"), EdgeKind::Calls, node);
    }
}
