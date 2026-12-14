//! Only type-position identifiers are references; tuple element binding names are excluded.

use extract_base_context::Walker as _;
use crate::types::emit_type_ref;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::syntax::is_builtin_type;

pub(crate) fn walk_csharp_type_position(ctx: &mut NativeWalker, node: Node, owner: &str) {
    stack_guard!();
    match node.kind() {
        "predefined_type" => return,
        "identifier" | "qualified_name" => {
            let text = ctx.walk_source().node_text(node);
            let name = text.rsplit('.').next().unwrap_or(text);
            if !is_builtin_type(name) {
                emit_type_ref(ctx, name, node, owner);
            }
            return;
        }
        "tuple_element" => {
            if let Some(ty) = node.child_by_field_name("type") {
                walk_csharp_type_position(ctx, ty, owner);
            }
            return;
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        walk_csharp_type_position(ctx, child, owner);
    }
}
