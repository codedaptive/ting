//! Builder routes point at the handler's last path segment, using the original line's UTF-16 column.

use resolve_framework_syntax::route_node;
use resolve_framework_syntax::source_site;
use resolve_framework_api::FrameworkExtractionResult;
use ::shared_model::EdgeKind;
use ::shared_model::Language;
use std::ops::Range;

pub(crate) fn push_rust_route(
    result: &mut FrameworkExtractionResult,
    file: &str,
    original: &str,
    at: usize,
    method: &str,
    path: &str,
    expression: Range<usize>,
    updated_at: i64,
) {
    let text = &original[expression.clone()];
    let Some(handler) = text.rsplit("::").find(|s| !s.is_empty()) else {
        return;
    };
    let offset = expression.end - text.len() + text.rfind(handler).unwrap_or_default();
    let before = &original[..offset];
    let mut route = route_node(file, original, at..at, &method.to_uppercase(), path, updated_at);
    route.language = Language::Rust;
    let mut reference = source_site(&route, handler.to_string(), EdgeKind::References);
    reference.line = u32::try_from(before.bytes().filter(|c| *c == b'\n').count())
        .unwrap_or(u32::MAX).saturating_add(1);
    reference.column = u32::try_from(before.rsplit('\n').next().unwrap_or_default().encode_utf16().count())
        .unwrap_or(u32::MAX);
    result.nodes.push(route);
    result.references.push(reference);
}
