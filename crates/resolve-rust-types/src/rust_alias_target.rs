//! `rust_alias_target`: type aliases and custom Deref target text retain their declaration's scope.

use crate::rust_name_captures::rust_name_captures;
use crate::rust_written_type::RustWrittenType;
use resolve_rust_roots::rust_node_offset;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_context::RustCx;
use shared_model::Node;

pub fn rust_alias_target(alias: &Node, cx: RustCx) -> Option<RustWrittenType> {
    let scopes = rust_scopes_of(&alias.file_path, cx)?;
    let start = rust_node_offset(alias, &scopes.line_starts, cx);
    let text = scopes
        .code
        .get(start.saturating_sub(64)..(start + 2000).min(scopes.code.len()))?;
    let m = rust_name_captures(&alias.name, text, |name| {
        format!(r"\btype\s+{name}\b\s*(?:<([^=;]*?)>)?\s*=\s*([^;]+);")
    })?;
    Some(RustWrittenType {
        text: m[2].trim().to_string(),
        file: alias.file_path.clone(),
        at: start,
        generics: Some(m[1].clone()),
        ..Default::default()
    })
}
