//! Constructor references attach to the current stack scope, positioned on the construction.

use ::shared::EdgeKind;
use ::tree_sitter::Node;
use extract_base_calls::instantiation_target;
use extract_base_context::{ExtractorContext, LanguageExtractor};

pub fn extract_instantiation(ctx: &mut ExtractorContext, node: Node) {
    if let Some((name, _)) = instantiation_target(node, &ctx.walk_source(), ctx.extractor.language()) {
        ctx.add_ref(name, EdgeKind::Instantiates, node);
    }
}

/// Built-in constructor shapes remain active when a language adds extra shapes.
pub fn is_instantiation(kind: &str, extractor: &dyn LanguageExtractor) -> bool {
    matches!(
        kind,
        "new_expression"
            | "object_creation_expression"
            | "instance_creation_expression"
            | "composite_literal"
            | "struct_expression"
            | "instance_expression"
    ) || extractor.instantiation_types().contains(&kind)
}
