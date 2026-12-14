//! PHP qualified types reference their last segment; primitive types and a fixed set of names are skipped.

use extract_base_context::Walker as _;
use crate::types::emit_type_ref;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

pub(crate) fn walk_php_type_position(ctx: &mut NativeWalker, node: Node, owner: &str) {
    stack_guard!();
    match node.kind() {
        "primitive_type" => return,
        "name" | "qualified_name" => {
            let name = ctx.walk_source().node_text(node).rsplit('\\').next().unwrap_or("");
            if !matches!(
                name,
                "self"
                    | "static"
                    | "parent"
                    | "mixed"
                    | "object"
                    | "iterable"
                    | "callable"
                    | "void"
                    | "null"
                    | "false"
                    | "true"
                    | "never"
                    | "array"
                    | "int"
                    | "float"
                    | "string"
                    | "bool"
            ) {
                emit_type_ref(ctx, name, node, owner);
            }
            return;
        }
        _ => {}
    }
    for child in node.named_children(&mut node.walk()) {
        walk_php_type_position(ctx, child, owner);
    }
}
