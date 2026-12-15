//! A resource, data, module, variable, output or provider block: its symbol, then the references its body makes
//! from that symbol. Blocks nested in it are part of its body, never symbols of their own.

use super::{
    describe_block, emit_module_providers_refs, emit_module_wiring, emit_provider_selection_ref, emit_references_in_body,
    read_string_attr, BlockHeader, EmitRefsOptions,
};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::NodeExtra;
use ::shared_model::NodeKind;
use ::tree_sitter::Node;

/// False (left to the default walker) for any other block type; true otherwise. A provider with a string `alias`
/// is addressed `<provider>.<alias>`, so aliased and default configurations do not collide on one name. The
/// `provider` and `providers` meta-arguments select a provider configuration, which the expression walk would misread
/// as a resource reference: they are referenced first, on their own, and skipped in the walk.
pub(crate) fn handle_declared_block(
    node: Node,
    header: &BlockHeader,
    body: Option<Node>,
    ctx: &mut ExtractorContext,
) -> bool {
    let Some(mut decl) = describe_block(&header.block_type, &header.labels) else {
        return false;
    };
    let block_type = header.block_type.as_str();
    let alias = body.filter(|_| block_type == "provider").and_then(|b| read_string_attr(b, "alias", &ctx.walk_source()));
    if let Some(alias) = alias.filter(|a| !a.is_empty()) {
        let provider = &header.labels[0];
        decl.name = format!("{provider}.{alias}");
        decl.qualified_name = format!("provider.{provider}.{alias}");
        decl.signature = format!("provider \"{provider}\" alias=\"{alias}\"");
    }
    let extra = NodeExtra {
        qualified_name: Some(decl.qualified_name),
        signature: Some(decl.signature),
        is_exported: Some(decl.kind == NodeKind::Variable),
        ..NodeExtra::default()
    };
    let Some(index) = ctx.create_node(decl.kind, &decl.name, node, extra) else {
        return true;
    };
    let Some(body) = body else {
        return true;
    };
    let id = ctx.result.nodes[index].id.clone();
    ctx.push_scope(id.clone());
    let skip_top_attrs: &'static [&'static str] = match block_type {
        "resource" | "data" => {
            emit_provider_selection_ref(body, ctx, &id);
            &["provider"]
        }
        "module" => {
            emit_module_providers_refs(body, ctx, &id);
            &["providers"]
        }
        _ => &[],
    };
    emit_references_in_body(body, ctx, &id, &EmitRefsOptions { skip_top_attrs, ..EmitRefsOptions::default() });
    if block_type == "module" {
        emit_module_wiring(&header.labels[0], node, body, ctx, &id);
    }
    ctx.pop_scope();
    true
}
