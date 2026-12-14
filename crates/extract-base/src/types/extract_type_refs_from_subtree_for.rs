//! The common type walker emits only type_identifier leaves, including repeated explicit passes.

use extract_base_context::Walker as _;
use crate::types::emit_type_ref;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::syntax::is_builtin_type;

pub fn extract_type_refs_from_subtree_for(ctx: &mut NativeWalker, node: Node, owner_id: &str) {
    stack_guard!();
    if node.kind() == "type_identifier" {
        let name = ctx.walk_source().node_text(node);
        if !is_builtin_type(name) {
            emit_type_ref(ctx, name, node, owner_id);
        }
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        extract_type_refs_from_subtree_for(ctx, child, owner_id);
    }
}
