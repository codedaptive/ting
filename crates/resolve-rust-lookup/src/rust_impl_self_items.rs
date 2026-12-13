//! `rust_impl_self_items`: identity of the type an impl header names, not its namesake in the same file.

use crate::rust_walked_items::rust_walked_items;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_blocks::rust_impl_at;
use resolve_rust_blocks::rust_inner_block_at;
use resolve_rust_uses::rust_block_at;
use resolve_rust_context::rust_uses_of;
use resolve_rust_context::RustCx;
use shared_model::Node;

/// Strict module-path ownership excludes reference impls and bare impls nested in function bodies.
pub(crate) fn rust_impl_self_items(method: &Node, cx: RustCx) -> Option<Vec<Node>> {
    let scopes = rust_scopes_of(&method.file_path, cx)?;
    let block = rust_impl_at(&scopes, rust_node_offset(method, &scopes.line_starts, cx))?;
    if block.is_trait {
        return None;
    }
    let (path, name, _, by_ref) =
        resolve_rust_types::rust_impl_self_type(scopes.code.get(block.at..block.from)?)?;
    if by_ref {
        return None;
    }
    if !path
        .first()
        .is_some_and(|p| matches!(p.as_str(), "crate" | "self" | "super"))
    {
        let uses = rust_uses_of(&method.file_path, cx);
        let module = rust_block_at(&uses.blocks, block.at).map(|i| uses.blocks[i].open);
        if rust_inner_block_at(&scopes, block.at).is_some_and(|b| Some(b.0) != module) {
            return None;
        }
    }
    let mut segments = if path.is_empty() {
        vec!["self".to_string()]
    } else {
        path
    };
    segments.push(name);
    rust_walked_items(&segments, &method.file_path, block.at, cx)
}
