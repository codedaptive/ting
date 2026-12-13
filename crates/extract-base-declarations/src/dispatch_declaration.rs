//! The declaration ladder of the main visitor, in source priority (f2b04c92 tree-sitter.ts:1579-2034).

use crate::{
    dispatch_type_declaration, dispatch_variable, extract_swift_member_property, is_cpp_constructor_declaration, visit_namespace,
};
use ::shared::Language;
use ::shared::NodeKind;
use ::tree_sitter::Node;
use extract_base_body::{extract_call, extract_kotlin_infix_call};
use extract_base_context::{DispatchOutcome, ExtractorContext, MemberForm, NodeExtra};
use extract_base_imports::{emit_re_export_refs, extract_import};
use extract_base_members::extract_data_member;
use extract_base_objects::{extract_assigned_object_owner, extract_store_collection_methods, looks_like_vue_store_file};
use extract_base_symbols::{
    extract_anonymous_class, extract_callable, extract_instantiation, extract_rust_impl_item, is_instantiation,
    is_vbnet_constructor_shaped_array_creation,
};

/// The first rung that claims `node` decides; the caller applies the outcome after the custom hook declined.
pub(crate) fn dispatch_declaration(ctx: &mut ExtractorContext, node: Node) -> DispatchOutcome {
    if ctx.extractor.language() == Language::Cpp && is_cpp_constructor_declaration(node, &ctx.walk_source()) {
        extract_callable(ctx, node, NodeKind::Method, None);
        return DispatchOutcome::Stop;
    }
    if matches!(ctx.extractor.language(), Language::C | Language::Cpp) && node.kind() == "preproc_function_def" {
        extract_function_like_macro(ctx, node);
        return DispatchOutcome::Stop;
    }
    if visit_namespace(ctx, node) {
        return DispatchOutcome::Stop;
    }
    // Function-as-value capture is independent of the rungs below: its container types have no handler.
    ctx.capture_fn_refs(node);
    // `window.App = {…}`: the object's functions are the path's members, its whole subtree handled there.
    if node.kind() == "assignment_expression" && extract_assigned_object_owner(ctx, node, true) {
        return DispatchOutcome::Stop;
    }
    if let Some(outcome) = dispatch_type_declaration(ctx, node) {
        return outcome;
    }
    let e = ctx.extractor;
    let kind = node.kind();
    if e.property_types().contains(&kind) && ctx.inside_class() {
        return extract_data_member(ctx, node, MemberForm::PropertyDeclaration);
    }
    if e.field_types().contains(&kind) && ctx.inside_class() {
        return extract_data_member(ctx, node, MemberForm::FieldDeclaration);
    }
    if let Some(outcome) = dispatch_variable(ctx, node) {
        return outcome;
    }
    if e.language() == Language::Swift
        && matches!(kind, "property_declaration" | "protocol_property_declaration")
        && ctx.inside_class()
    {
        return extract_swift_member_property(ctx, node);
    }
    dispatch_expression(ctx, node)
}

/// A C/C++ function-like macro is a value, never a callee: a constant carrying the directive as its
/// signature, which the resolver reads to refuse binding a macro call elsewhere (tree-sitter.ts:1590-1604).
fn extract_function_like_macro(ctx: &mut ExtractorContext, node: Node) {
    if let Some(name) = node.child_by_field_name("name") {
        let name = ctx.walk_source().node_text(name).to_string();
        let extra = NodeExtra {
            signature: Some(ctx.walk_source().node_text(node).trim().to_string()),
            ..NodeExtra::default()
        };
        ctx.create_node(NodeKind::Constant, &name, node, extra);
    }
}

/// Imports, re-exports, calls and instantiations: each extracted, then its children walked, except an
/// anonymous class body an instantiation consumed.
fn dispatch_expression(ctx: &mut ExtractorContext, node: Node) -> DispatchOutcome {
    let e = ctx.extractor;
    let kind = node.kind();
    if e.import_types().contains(&kind) {
        extract_import(ctx, node);
    } else if is_re_export(ctx, node) {
        let before = ctx.result.nodes.len();
        extract_import(ctx, node);
        ctx.re_export_imports += ctx.result.nodes.len() - before;
        if !ctx.node_stack.is_empty() {
            emit_re_export_refs(ctx, node);
        }
    } else if let Some(exported) = vue_store_export(ctx, node) {
        // A Vuex module's collection methods are extracted one by one, so the subtree is done.
        if let Some(config) = exported.filter(|v| matches!(v.kind(), "object" | "object_expression")) {
            extract_store_collection_methods(ctx, config);
            return DispatchOutcome::Stop;
        }
    } else if e.call_types().contains(&kind) {
        extract_call(ctx, node);
    } else if e.language() == Language::Kotlin && kind == "infix_expression" {
        extract_kotlin_infix_call(ctx, node);
    } else if is_instantiation(kind, e) || is_vbnet_constructor_shaped_array_creation(node, e.language()) {
        extract_instantiation(ctx, node);
        if extract_anonymous_class(ctx, node) {
            return DispatchOutcome::Stop;
        }
    } else if kind == "impl_item" {
        extract_rust_impl_item(ctx, node);
    }
    DispatchOutcome::ContinueChildren
}

/// The exported value of a TS/JS `export default` in a file that looks like a Vue store, or `None` when the
/// rung does not apply (tree-sitter.ts:1980-1990).
fn vue_store_export<'t>(ctx: &ExtractorContext, node: Node<'t>) -> Option<Option<Node<'t>>> {
    let ts_js = matches!(
        ctx.extractor.language(),
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
    );
    (node.kind() == "export_statement" && ts_js && looks_like_vue_store_file(ctx)).then(|| node.child_by_field_name("value"))
}

/// `export … from './y'` in the TS/JS family and ArkTS: a dependency on the module, like an import
/// (tree-sitter.ts:1959-1971).
fn is_re_export(ctx: &ExtractorContext, node: Node) -> bool {
    node.kind() == "export_statement"
        && matches!(
            ctx.extractor.language(),
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx | Language::Arkts
        )
        && node.child_by_field_name("source").is_some()
}
