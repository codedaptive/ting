//! Shape 1 of the ArkTS call branch, fork 4fdda779 tree-sitter.ts:5809-5842.

use super::emit_attribute::emit_attribute;
use extract_base_context::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

/// `Column({space: 8}) { … }.height('100%')` is one `arkui_component_expression`: the component (`function:`) is a
/// plain-named call at the expression's start, which resolves to the child `@Component struct`; each chained
/// attribute (a `property_identifier` child) is a dotted call, with the `arguments` child that follows it before the
/// next attribute as its arguments.
pub(crate) fn component_call(node: Node, ctx: &mut ExtractorContext) {
    if let Some(component) = node.child_by_field_name("function").filter(|f| f.kind() == "identifier") {
        let name = ctx.walk_source().node_text(component).to_string();
        ctx.add_ref(name, EdgeKind::Calls, node);
    }
    let children: Vec<Node> = node.children(&mut node.walk()).collect();
    for (i, child) in children.iter().enumerate() {
        if child.kind() != "property_identifier" {
            continue;
        }
        let args = children[i + 1..]
            .iter()
            .take_while(|next| next.kind() != "property_identifier")
            .find(|next| next.kind() == "arguments");
        emit_attribute(*child, args.copied(), ctx);
    }
}
