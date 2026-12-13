//! `declares_rust_variant`: is a node a Rust enum that declares a variant?

use resolve_rust_context::RustCx;
use ::shared::Node;
use ::shared::NodeKind;

/// Whether `ty` is an enum that declares `variant` (the fork's `declaresRustVariant`, #2328).
pub fn declares_rust_variant(ty: &Node, variant: &str, cx: RustCx) -> bool {
    if ty.kind != NodeKind::Enum {
        return false;
    }
    let qualified = format!("{}::{variant}", ty.qualified_name);
    cx.ctx
        .get_nodes_in_file(&ty.file_path)
        .iter()
        .any(|n| n.kind == NodeKind::EnumMember && n.qualified_name == qualified)
}
