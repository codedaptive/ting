//! A `val` / `var` property (kotlin.ts:282-342 at 4fdda779, visitNode's property branch). The name nests under
//! `variable_declaration`, which the generic variable and field paths cannot read.

use super::kotlin_binding_is_val::kotlin_binding_is_val;
use super::kotlin_following_accessors::kotlin_following_accessors;
use super::kotlin_property_initializers::kotlin_property_initializers;
use super::kotlin_property_kind::kotlin_property_kind;
use super::kotlin_property_name::kotlin_property_name;
use super::kotlin_visibility::kotlin_visibility;
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::tree_sitter::Node;

/// Consumes the property. A destructuring or local declaration mints no node, but its initializers are code,
/// walked at the enclosing scope (an `init` block's `val q = load()` is the class calling `load`). A named one
/// becomes its kind's node, and its initializers and own-line accessors are walked attributed to it, so a
/// callback field's lambda gives its calls to the field. False only for an empty name.
pub(super) fn visit_kotlin_property(node: Node, ctx: &mut ExtractorContext) -> bool {
    let source = ctx.walk_source();
    let Some(name_node) = kotlin_property_name(node) else {
        walk_at_enclosing_scope(node, ctx);
        return true;
    };
    let name = source.node_text(name_node);
    if name.is_empty() {
        return false;
    }
    let Some(kind) = kotlin_property_kind(node, &source) else {
        walk_at_enclosing_scope(node, ctx);
        return true;
    };
    let keyword = if kotlin_binding_is_val(node, &source) { "val" } else { "var" };
    // The fork reads a `type` field, which tree-sitter-kotlin does not define (kotlin.ts:314-317).
    let signature = node
        .child_by_field_name("type")
        .map(|ty| format!("{keyword} {name}: {}", source.node_text(ty)));
    let extra = NodeExtra { signature, visibility: Some(kotlin_visibility(node, &source)), ..NodeExtra::default() };
    if let Some(index) = ctx.create_node(kind, name, node, extra) {
        let id = ctx.result.nodes[index].id.clone();
        ctx.push_scope(id.clone());
        for init in kotlin_property_initializers(node) {
            ctx.walk_initializer(init, &id);
        }
        for accessor in kotlin_following_accessors(node) {
            ctx.visit_function_body(accessor, &id);
        }
        ctx.pop_scope();
    }
    true
}

fn walk_at_enclosing_scope(node: Node, ctx: &mut ExtractorContext) {
    for init in kotlin_property_initializers(node) {
        ctx.visit_function_body(init, "");
    }
}
