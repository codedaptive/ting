//! One node of an executable body, in the pinned order (f2b04c92 tree-sitter.ts:7464-7745).

use crate::{
    body_structure_kind, extract_body_callable, extract_body_calls, extract_cpp_stack_construction, extract_dart_body_type_ref,
    extract_rust_route_macro, extract_static_member_ref, record_cpp_fn_ptr_bindings,
};
use ::shared::EdgeKind;
use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_imports::extract_import;
use extract_base_members::extract_structure;
use extract_base_objects::{extract_assigned_object_owner, extract_local_object};
use extract_base_symbols::extract_rust_impl_item;
use extract_base_syntax::type_annotations_enabled;

/// `parent` is the walk's parent, absent at the body's root. Owned object literals, named callables and
/// structures consume their own subtrees; everything else is captured, linked and recursed into, with every
/// reference owned by the active scope.
pub fn visit_body_node(ctx: &mut ExtractorContext, node: Node, parent: Option<Node>) {
    stack_guard!();
    let kind = node.kind();
    let language = ctx.extractor.language();
    // A function-like macro defined inside a body is still a macro (#1838).
    if matches!(language, Language::C | Language::Cpp) && kind == "preproc_function_def" {
        ctx.visit_node(node);
        return;
    }
    // Function bodies are walked here, not by the main visitor, so the capture fires in both walkers (#756).
    ctx.capture_fn_refs(node);
    // A named object literal in a body owns its function members, and so does `window.App = {…}` (#2300).
    if (kind == "variable_declarator" && extract_local_object(ctx, node))
        || (kind == "assignment_expression" && extract_assigned_object_owner(ctx, node, false))
    {
        return;
    }
    match kind {
        "macro_invocation" => extract_rust_route_macro(ctx, node),
        // The walk below still descends into the impl for its methods.
        "impl_item" => extract_rust_impl_item(ctx, node),
        // A CFML `include "x.cfm";` in a function body includes the template there, as it does at component
        // scope (#2651).
        "include_statement" if language == Language::Cfscript => extract_import(ctx, node),
        _ => {}
    }
    if extract_body_calls(ctx, node) {
        return;
    }
    if language == Language::Cpp {
        if kind == "declaration" {
            extract_cpp_stack_construction(ctx, node);
        }
        record_cpp_fn_ptr_bindings(ctx, node);
    }
    extract_static_member_ref(ctx, node, parent);
    // A member read that may run code, Dart's `x.area` getter (#2338).
    if let Some((name, syntax)) = ctx.extractor.hooks().member_read(node, parent, &ctx.walk_source()) {
        if ctx.node_stack.last().is_some_and(|id| !id.is_empty()) {
            ctx.add_ref(name, EdgeKind::References, syntax);
        }
    }
    if language == Language::Dart {
        extract_dart_body_type_ref(ctx, node);
    }
    // A local's annotated type is the enclosing function's dependency; the local gets no node (the data-flow
    // frontier), and the recursion below still walks its initializer.
    if kind == "variable_declarator" && type_annotations_enabled(language) {
        if let Some(owner) = ctx.node_stack.last().filter(|id| !id.is_empty()).cloned() {
            ctx.extract_variable_type_annotation_for(node, &owner);
        }
    }
    if extract_body_callable(ctx, node) {
        return;
    }
    if let Some(structure) = body_structure_kind(ctx, node) {
        extract_structure(ctx, node, structure);
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        visit_body_node(ctx, child, Some(node));
    }
}
