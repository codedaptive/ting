//! `walk_pattern`: the names a pattern binds, each with the pattern it sits in.

use std::collections::HashMap;

use ::strip_comments_rust::is_ident_char;

use crate::is_binding_name::is_binding_name;
use resolve_rust_blocks::read_path;
use resolve_scope_data::RustPatternSite;
use resolve_rust_blocks::simple_binding;
use resolve_rust_tokens::skip_space;
use resolve_rust_tokens::split_top;
use resolve_rust_tokens::top_colon;

/// The fields of a struct pattern `Path { a, b: pat, .. }` between `from` and `to`.
fn walk_fields(code: &str, from: usize, to: usize, close: &HashMap<usize, usize>, path: &str, emit: &mut dyn FnMut(&str, usize, Option<RustPatternSite>)) {
    let b = code.as_bytes();
    for (a, e) in split_top(b, from, to, close, false) {
        let site = |field: &str| RustPatternSite {
            path: path.to_string(),
            index: None,
            field: Some(field.to_string()),
        };
        if let Some(colon) = top_colon(b, a, e, close) {
            let field = code.get(a..colon).unwrap_or_default().trim();
            let word = !field.is_empty() && field.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_');
            if word {
                walk_pattern(code, colon + 1, e, close, Some(&site(field)), emit);
            }
            continue;
        }
        // `name`, `ref name`, `mut name`, `ref mut name` bind the field of that name.
        let text = code.get(a..e).unwrap_or_default();
        if let Some((name, at)) = simple_binding(text, true).filter(|(n, _)| is_binding_name(n)) {
            emit(name, a + at, Some(site(name)));
        }
    }
}

/// The names the pattern between `from` and `to` binds, each with the tuple-struct, variant or struct pattern it sits
/// in, innermost first (the fork's `walkPattern`); `site` is the pattern around this one. `emit` gets each name, its
/// offset and its site.
pub(crate) fn walk_pattern(
    code: &str,
    from: usize,
    to: usize,
    close: &HashMap<usize, usize>,
    site: Option<&RustPatternSite>,
    emit: &mut dyn FnMut(&str, usize, Option<RustPatternSite>),
) {
    let b = code.as_bytes();
    let group_end = |open: usize| close.get(&open).copied().unwrap_or(to).min(to);
    let mut p = from;
    while p < to && p < b.len() {
        let c = b[p];
        if c == b'(' || c == b'[' {
            // A tuple or a slice: its fields' types are not read here.
            let end = group_end(p);
            for (a, e) in split_top(b, p + 1, end, close, false) {
                walk_pattern(code, a, e, close, None, emit);
            }
            p = end + 1;
            continue;
        }
        if !(c.is_ascii_alphabetic() || c == b'_') || is_ident_char(p.checked_sub(1).map(|j| b[j])) {
            p += 1;
            continue;
        }
        let (segments, path_end) = read_path(code, p);
        if segments.is_empty() {
            p += 1;
            continue;
        }
        let after = skip_space(b, path_end);
        let written = segments.join("::");
        match b.get(after) {
            Some(b'(') => {
                let end = group_end(after);
                for (index, (a, e)) in split_top(b, after + 1, end, close, false).into_iter().enumerate() {
                    let inner = RustPatternSite { path: written.clone(), index: Some(index), field: None };
                    walk_pattern(code, a, e, close, Some(&inner), emit);
                }
                p = end + 1;
            }
            Some(b'{') => {
                let end = group_end(after);
                walk_fields(code, after + 1, end, close, &written, emit);
                p = end + 1;
            }
            next => {
                if segments.len() == 1 && is_binding_name(segments[0]) {
                    emit(segments[0], p, site.cloned());
                }
                // `name @ pattern`: the subpattern binds in its own right.
                p = if next == Some(&b'@') { after + 1 } else { path_end };
            }
        }
    }
}
