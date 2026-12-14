//! Class, interface, struct, union and enum creation, with bodies walked through the main visitor
//! (f2b04c92 tree-sitter.ts:2694-2740, 2876-3041). Type aliases take `extract_type_alias` instead.

use extract_base_context::Walker as _;
use crate::members::{class_expression_head, extract_c_member_type_refs, open_cpp_body_scope, walk_enum_body, CLASS_EXPRESSION_LANGUAGES};
use ::shared_model::NodeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::symbols::{extract_decorators, extract_inheritance, extract_name, symbol_metadata};
use crate::types::extract_csharp_primary_ctor_param_refs;

pub fn extract_structure(ctx: &mut NativeWalker, node: Node, kind: NodeKind) {
    let extractor = ctx.extractor;
    let body = extractor
        .hooks()
        .resolve_body(node, extractor.body_field())
        .or_else(|| node.child_by_field_name(extractor.body_field()));
    if body.is_none() && skips_bodiless(node, kind, ctx) {
        return;
    }
    // An unnamed structure is not discarded for its `<anonymous>` name (tree-sitter.ts:2061 refuses only "").
    let name = extract_name(node, ctx);
    let mut extra = symbol_metadata(node, kind, ctx);
    // A class expression's name is bound inside the expression alone, so no module exports the class by it,
    // and its head is its signature: a declaration has none (tree-sitter.ts:2707-2719).
    let expression = node.kind() == "class" && CLASS_EXPRESSION_LANGUAGES.contains(&extractor.language());
    if expression {
        extra.is_exported = Some(false);
        extra.signature = body.map(|body| class_expression_head(&ctx.walk_source(), node, body));
    }
    let scoped = (kind != NodeKind::Interface && kind != NodeKind::Enum)
        .then(|| extractor.hooks().class_scope(node, &ctx.walk_source()))
        .flatten()
        .map(|scope| ctx.compose_receiver_qualified_name(&scope, &name));
    extra.qualified_name.clone_from(&scoped);
    let Some(index) = ctx.create_node(kind, &name, node, extra) else {
        return;
    };
    let id = ctx.result.nodes[index].id.clone();
    if let Some(scoped) = scoped {
        ctx.object_path_owners.insert(id.clone(), scoped);
    }
    if !matches!(kind, NodeKind::Interface | NodeKind::Enum) {
        open_cpp_body_scope(ctx, index, body);
    }
    let entry = ctx.node_stack.clone();
    ctx.push_scope(id.clone());
    extract_inheritance(ctx, node);
    // The class and aggregate paths read member types (tree-sitter.ts:2776, 3017); enums do not.
    if !matches!(kind, NodeKind::Interface | NodeKind::Enum) {
        extract_c_member_type_refs(ctx, node, index);
    }
    if matches!(
        kind,
        NodeKind::Class | NodeKind::Trait | NodeKind::Module | NodeKind::Struct | NodeKind::Union
    ) {
        extract_csharp_primary_ctor_param_refs(ctx, node, &id);
    }
    // Only the class path decorates (tree-sitter.ts:2733-2736); a class-typed node classified as a struct,
    // enum or interface takes that kind's path, which records no decorators.
    let class_path =
        extractor.class_types().contains(&node.kind()) || extractor.options().extra_class_types.contains(&node.kind());
    let class_like = matches!(kind, NodeKind::Class | NodeKind::Trait | NodeKind::Module);
    if class_path && class_like {
        extract_decorators(ctx, node, index);
    }
    match (kind, body) {
        (NodeKind::Enum, Some(body)) => walk_enum_body(ctx, body),
        // A bodiless positional record has no members to visit.
        (NodeKind::Struct | NodeKind::Union, None) => {}
        _ => ctx.visit_named_children(body.unwrap_or(node)),
    }
    if class_like {
        extractor.hooks().synthesize_members(node, ctx);
    }
    ctx.node_stack = entry;
}

/// A bodiless declaration that is not a definition: an enum always, a struct or union unless it is a C#
/// positional record or the language allows bodiless structs, a class where the language opts in.
fn skips_bodiless(node: Node, kind: NodeKind, ctx: &NativeWalker) -> bool {
    let options = ctx.extractor.options();
    match kind {
        NodeKind::Class | NodeKind::Trait | NodeKind::Module => options.skip_bodiless_class,
        NodeKind::Struct | NodeKind::Union => node.kind() != "record_declaration" && !options.allow_bodiless_struct,
        NodeKind::Enum => true,
        _ => false,
    }
}
