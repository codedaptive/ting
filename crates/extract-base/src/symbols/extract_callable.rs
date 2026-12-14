//! Function and method scopes share body traversal, with receiver ownership preserved.

use extract_base_context::Walker as _;
use crate::symbols::{extract_decorators, extract_name, find_type_in_scope, symbol_metadata};
use ::shared_model::{Language, NodeKind};
use ::tree_sitter::Node;
use crate::calls::commonjs_export_name;
use crate::context::{is_owned_object_kind, NativeWalker};
use crate::markup::contains_edge;

/// `owned_key` names an owned object member (f2b04c92 `nameOverride`). Otherwise use the syntax name,
/// falling back for anonymous function values to a variable declarator or CommonJS export assignment.
pub fn extract_callable(ctx: &mut NativeWalker, node: Node, mut kind: NodeKind, owned_key: Option<Node>) {
    let extractor = ctx.extractor;
    let body = extractor
        .hooks()
        .resolve_body(node, extractor.body_field())
        .or_else(|| node.child_by_field_name(extractor.body_field()));
    let receiver = extractor.hooks().receiver_type(node, &ctx.walk_source());
    if receiver.is_some() {
        kind = NodeKind::Method;
    }
    if kind == NodeKind::Method && !ctx.inside_class() && !extractor.options().methods_are_top_level && receiver.is_none() {
        if node.parent().is_some_and(|p| is_owned_object_kind(p.kind())) {
            ctx.visit_parameter_defaults(node, body);
            if let Some(body) = body {
                ctx.visit_function_body(body, "");
            }
            return;
        }
        kind = NodeKind::Function;
    }
    let (name, commonjs_export) = match owned_key {
        Some(key) => (object_key_name(ctx.walk_source().node_text(key)), false),
        None => binding_name(node, ctx),
    };
    // Only the function path drops an unnamed callable; a method keeps `<anonymous>`
    // (tree-sitter.ts:2339, 2791-2835).
    if name == "<anonymous>" && kind == NodeKind::Function {
        ctx.visit_parameter_defaults(node, body);
        if let Some(body) = body {
            ctx.visit_function_body(body, "");
        }
        return;
    }
    if extractor.hooks().misparsed_function(&name, node, &ctx.walk_source()) {
        if let Some(body) = body {
            ctx.visit_function_body(body, "");
        }
        return;
    }
    let mut extra = symbol_metadata(node, kind, ctx);
    if commonjs_export {
        extra.is_exported = Some(true);
    }
    extra.qualified_name = receiver
        .as_ref()
        .map(|receiver| ctx.compose_receiver_qualified_name(receiver, &name));
    let Some(index) = ctx.create_node(kind, &name, node, extra) else {
        return;
    };
    let id = ctx.result.nodes[index].id.clone();
    if !ctx.inside_class() {
        if let Some(owner) = receiver.and_then(|receiver| receiver_owner(node, &receiver, ctx)) {
            ctx.result.edges.push(contains_edge(&owner, &id));
        }
    }
    ctx.push_scope(id.clone());
    ctx.extract_type_annotations(node);
    extract_decorators(ctx, node, index);
    ctx.visit_parameter_defaults(node, body);
    if let Some(body) = body {
        ctx.visit_function_body(body, &id);
    }
    ctx.pop_scope();
}

/// Rust ownership shares the impl trait-edge lookup; other languages match the receiver among extracted types.
fn receiver_owner(node: Node, receiver: &str, ctx: &NativeWalker) -> Option<String> {
    if ctx.extractor.language() == Language::Rust {
        let mut parent = node.parent();
        while let Some(ancestor) = parent {
            if ancestor.kind() == "impl_item" {
                return find_type_in_scope(ctx, ancestor);
            }
            parent = ancestor.parent();
        }
        return None;
    }
    ctx.result
        .nodes
        .iter()
        .find(|node| {
            node.name == receiver
                && matches!(
                    node.kind,
                    NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Trait
                )
        })
        .map(|node| node.id.clone())
}

/// An anonymous function value is named by what binds it: its variable declarator, or the property a
/// CommonJS export assignment (`exports.getItems = async () => {…}`) binds it to, which also exports it
/// (f2b04c92 tree-sitter.ts:2307-2337). The flag is true only for the export assignment.
fn binding_name(node: Node, ctx: &NativeWalker) -> (String, bool) {
    let name = extract_name(node, ctx);
    let function_value = matches!(node.kind(), "arrow_function" | "function_expression" | "generator_function");
    let Some(parent) = node.parent().filter(|_| name == "<anonymous>" && function_value) else {
        return (name, false);
    };
    match parent.kind() {
        "variable_declarator" => parent.child_by_field_name("name").map_or((name, false), |binding| {
            (ctx.walk_source().node_text(binding).to_string(), false)
        }),
        "assignment_expression" => commonjs_export_name(parent, node, &ctx.walk_source(), ctx.extractor.language())
            .map_or((name, false), |export| (export, true)),
        _ => (name, false),
    }
}

/// Property-key text with one surrounding quote stripped from each end (f2b04c92 `objectKeyName`).
fn object_key_name(key: &str) -> String {
    let quotes = ['\'', '"', '`'];
    let key = key.strip_prefix(quotes).unwrap_or(key);
    key.strip_suffix(quotes).unwrap_or(key).to_string()
}
