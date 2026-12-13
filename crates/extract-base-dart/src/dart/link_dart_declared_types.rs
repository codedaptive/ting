//! visitNode's declared-type branches, fork 4fdda779 languages/dart.ts:125-126, 580-597, 605-610.

use super::members::is_dart_member_body;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

fn is_entry_list(kind: &str) -> bool {
    matches!(kind, "initialized_identifier_list" | "static_final_declaration_list")
}

/// Dart fields and top-level variables mint no nodes, so a declared type is its owner's (#2327): a field's
/// (`final Report report;`) is its class's, every child of the field `declaration` but its entries; a top-level
/// variable's, laid out directly under `program` (`Report? x;`, `List<Report> xs = [];`), is the file's. Each
/// entry's initializer is walked when the walk reaches it.
pub(super) fn link_dart_declared_types(node: Node, ctx: &mut ExtractorContext) {
    let Some(owner) = ctx.node_stack.last().filter(|id| !id.is_empty()).cloned() else {
        return;
    };
    let parent = node.parent().map(|p| p.kind());
    if node.kind() == "declaration" {
        let is_field =
            parent.is_some_and(is_dart_member_body) && node.named_children(&mut node.walk()).any(|c| is_entry_list(c.kind()));
        if is_field {
            for child in node.named_children(&mut node.walk()).filter(|c| !is_entry_list(c.kind())) {
                extract_base_symbols::link_dart_types(ctx, child, &owner);
            }
        }
        return;
    }
    let top_level_type = matches!(
        node.kind(),
        "type_identifier" | "type_arguments" | "function_type" | "record_type"
    );
    if top_level_type && parent == Some("program") {
        extract_base_symbols::link_dart_types(ctx, node, &owner);
    }
}
