//! Associated Rust bindings use the impl's declared type even without a separately declared owner node.

use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::syntax::rust_impl_type_name;

pub fn rust_item_owner(ctx: &NativeWalker, node: Node) -> Option<String> {
    let implementation = node
        .parent()
        .filter(|n| n.kind() == "declaration_list")?
        .parent()
        .filter(|n| n.kind() == "impl_item")?;
    let mut ty = implementation.child_by_field_name("type")?;
    while ty.kind() == "reference_type" {
        ty = ty.child_by_field_name("type")?;
    }
    rust_impl_type_name(Some(ty), &ctx.walk_source()).or_else(|| {
        Some(
            ctx.walk_source()
                .node_text(ty)
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" "),
        )
    })
}

use extract_base_context::Walker as _;
