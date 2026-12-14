//! Vue module default-export configs expose collection functions at the enclosing scope.

use extract_base_context::Walker as _;
use crate::objects::{extract_object_literal_functions, store_collection_objects};
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub fn extract_store_collection_methods(ctx: &mut NativeWalker, config: Node) {
    for object in store_collection_objects(config, &ctx.walk_source()) {
        extract_object_literal_functions(ctx, object);
    }
}
