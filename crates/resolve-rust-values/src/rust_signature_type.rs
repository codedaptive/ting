//! `rust_signature_type`: return type text is read inside the function's parameter scope.

use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_base_cache::owned_captures;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use shared_model::Node;

pub(crate) fn rust_signature_type(node: &Node, cx: RustCx) -> Option<RustWrittenType> {
    let signature = node.signature.as_deref()?;
    if !signature.starts_with('(') {
        return None;
    }
    let mut depth = 0;
    let end = signature.bytes().enumerate().find_map(|(i, c)| {
        match c {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        None
    })?;
    let text = owned_captures(r"^\s*->\s*([\s\S]+)$", signature.get(end + 1..)?)?[1]
        .trim()
        .to_string();
    let scopes = rust_scopes_of(&node.file_path, cx)?;
    let start = rust_node_offset(node, &scopes.line_starts, cx);
    let at = scopes
        .fns
        .iter()
        .find(|f| f.at >= start && f.at <= start + 512)
        .map_or(start, |f| f.from + 1);
    Some(RustWrittenType {
        text,
        file: node.file_path.clone(),
        at,
        ..Default::default()
    })
}
