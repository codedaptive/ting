//! `rust_enum_variants`: an enum's variant of a name.

use resolve_rust_context::RustCx;
use shared_model::Node;
use shared_model::NodeKind;

/// The variant `name` of the Rust enum `e` (the fork's `rustEnumVariants`): the `enum_member` written inside its lines
/// and qualified by it, not a namesake's in the same file.
pub fn rust_enum_variants(e: &Node, name: &str, cx: RustCx) -> Vec<Node> {
    let qualified = format!("{}::{name}", e.qualified_name);
    let end = e.end_line.max(e.start_line);
    cx.ctx
        .get_nodes_in_file(&e.file_path)
        .into_iter()
        .filter(|n| n.kind == NodeKind::EnumMember && n.qualified_name == qualified)
        .filter(|n| n.start_line >= e.start_line && n.start_line <= end)
        .collect()
}
