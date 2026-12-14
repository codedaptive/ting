//! Ordinary aliases continue declaration traversal; resolved aggregates consume their inner definition.

use extract_base_context::Walker as _;
use crate::members::{
    c_alias_type_names, extract_resolved_alias, extract_ts_tuple_contract_names, extract_ts_type_alias_members, push_c_type_refs,
};
use ::shared_model::{Language, NodeKind};
use ::tree_sitter::Node;
use crate::context::{NativeWalker, NodeExtra};
use crate::symbols::{docstring_for, extract_name, rust_item_owner};
use crate::syntax::type_annotations_enabled;
use crate::types::{extract_dart_alias_refs, extract_go_type_refs, extract_type_refs_from_subtree_for};

pub fn extract_type_alias(ctx: &mut NativeWalker, node: Node) -> bool {
    let name = extract_name(node, ctx);
    if name == "<anonymous>" {
        return false;
    }
    let resolved = ctx.extractor.hooks().type_alias_kind(node, &ctx.walk_source());
    if let Some(kind @ (NodeKind::Struct | NodeKind::Union | NodeKind::Enum | NodeKind::Interface)) = resolved {
        extract_resolved_alias(ctx, node, &name, kind);
        return true;
    }
    let rust = ctx.extractor.language() == Language::Rust;
    let Some(index) = ctx.create_node(
        NodeKind::TypeAlias,
        &name,
        node,
        NodeExtra {
            docstring: docstring_for(node, ctx),
            is_exported: ctx.extractor.metadata().is_exported(node, &ctx.walk_source()),
            visibility: if rust {
                ctx.extractor.metadata().visibility_in(node, &ctx.walk_source())
            } else {
                None
            },
            qualified_name: if rust {
                rust_item_owner(ctx, node).map(|owner| format!("{owner}::{name}"))
            } else {
                None
            },
            ..Default::default()
        },
    ) else {
        return false;
    };
    // A C, C++ or Objective-C alias references what it names, so a change to a struct reaches what holds the
    // alias.
    if matches!(ctx.extractor.language(), Language::C | Language::Cpp | Language::Objc) {
        let owner = ctx.result.nodes[index].id.clone();
        push_c_type_refs(ctx, c_alias_type_names(node, &name, &ctx.walk_source()), &owner);
    }
    if !type_annotations_enabled(ctx.extractor.language()) {
        return false;
    }
    let owner = ctx.result.nodes[index].id.clone();
    if let Some(value) = node.child_by_field_name("value") {
        extract_type_refs_from_subtree_for(ctx, value, &owner);
        if matches!(
            ctx.extractor.language(),
            Language::Typescript | Language::Tsx | Language::Arkts
        ) {
            extract_ts_type_alias_members(ctx, value, index);
            extract_ts_tuple_contract_names(ctx, value, index);
        }
    } else {
        match ctx.extractor.language() {
            Language::Go => {
                if let Some(ty) = node.child_by_field_name("type") {
                    extract_go_type_refs(ctx, ty, node, &owner, true);
                }
            }
            Language::Dart => extract_dart_alias_refs(ctx, node, &owner),
            _ => {}
        }
    }
    false
}
