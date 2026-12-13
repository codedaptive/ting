//! Vue module default-export configs expose collection functions at the enclosing scope.

use crate::{extract_object_literal_functions, store_collection_objects};
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;

pub fn extract_store_collection_methods(ctx: &mut ExtractorContext, config: Node) {
    for object in store_collection_objects(config, &ctx.walk_source()) {
        extract_object_literal_functions(ctx, object);
    }
}
