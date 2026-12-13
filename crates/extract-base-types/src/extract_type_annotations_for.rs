//! Native type-position dispatch precedes the common configured parameter and return passes.

use crate::{extract_csharp_type_refs, extract_dart_type_refs, extract_php_type_refs, extract_type_refs_from_subtree_for};
use ::shared::Language;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_syntax::type_annotations_enabled;

pub fn extract_type_annotations_for(ctx: &mut ExtractorContext, node: Node, owner_id: &str) {
    let language = ctx.extractor.language();
    if !type_annotations_enabled(language) {
        return;
    }
    match language {
        Language::Csharp => {
            extract_csharp_type_refs(ctx, node, owner_id);
            return;
        }
        Language::Php => {
            extract_php_type_refs(ctx, node, owner_id);
            return;
        }
        Language::Dart => {
            extract_dart_type_refs(ctx, node, owner_id);
            return;
        }
        _ => {}
    }
    let mut cursor = node.walk();
    if language == Language::Scala {
        for params in node.named_children(&mut cursor).filter(|n| n.kind() == "parameters") {
            extract_type_refs_from_subtree_for(ctx, params, owner_id);
        }
    } else {
        let field = ctx.extractor.params_field();
        if let Some(params) = node.child_by_field_name(if field.is_empty() { "parameters" } else { field }) {
            extract_type_refs_from_subtree_for(ctx, params, owner_id);
        }
    }
    let field = ctx.extractor.return_field();
    if let Some(returns) = node.child_by_field_name(if field.is_empty() { "return_type" } else { field }) {
        extract_type_refs_from_subtree_for(ctx, returns, owner_id);
    }
    if language == Language::Scala {
        if let Some(bounds) = node.named_children(&mut cursor).find(|n| n.kind() == "type_parameters") {
            extract_type_refs_from_subtree_for(ctx, bounds, owner_id);
        }
    }
    // A return field can also be this child: the source intentionally emits both passes.
    if let Some(annotation) = node.named_children(&mut cursor).find(|n| n.kind() == "type_annotation") {
        extract_type_refs_from_subtree_for(ctx, annotation, owner_id);
    };
}
