//! Constructor references attach to the current stack scope, positioned on the construction.

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::calls::instantiation_target;
use crate::context::{NativeWalker, LanguageExtractor};

pub fn extract_instantiation(ctx: &mut NativeWalker, node: Node) {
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
