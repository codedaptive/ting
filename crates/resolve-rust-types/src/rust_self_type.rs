//! `rust_self_type`: the implementing type or trait named by Self at a source site.

use resolve_base_cache::owned_captures;
use crate::rust_path_head::rust_path_head;
use resolve_rust_context::rust_lines_of;
use resolve_rust_impls::parse_rust_impl_header;
use resolve_rust_impls::rust_impl_line_at;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

/// Name, written path root, implemented trait and whether this is a trait's own body.
pub fn rust_self_type(
    r: &UnresolvedRef,
    cx: RustCx,
) -> Option<(String, Vec<String>, Option<String>, bool)> {
    let line = usize::try_from(rust_impl_line_at(&r.file_path, r.line, cx))
        .ok()?
        .checked_sub(1)?;
    let lines = rust_lines_of(&r.file_path, cx)?;
    let mut text = String::new();
    for l in lines.iter().skip(line).take(8) {
        text.push_str(l.split("//").next().unwrap_or_default());
        text.push(' ');
        if text.contains('{') {
            break;
        }
    }
    if let Some(m) = owned_captures(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:unsafe\s+)?trait\s+([A-Za-z_]\w*)",
        &text,
    ) {
        return Some((m[1].clone(), vec![], None, true));
    }
    let header = parse_rust_impl_header(&text);
    let m = if header.is_some() {
        owned_captures(
            r"\sfor\s+(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?((?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*)",
            &text,
        )?
    } else {
        owned_captures(
            r"\bimpl\b\s*(?:<(?:[^<>]|<[^<>]*>)*>)?\s*((?:[A-Za-z_]\w*\s*::\s*)*[A-Za-z_]\w*)",
            &text,
        )?
    };
    let (path, name, _) = rust_path_head(&m[1])?;
    Some((
        name,
        path.first().cloned().into_iter().collect(),
        header.map(|h| h.trait_name).filter(|s| !s.is_empty()),
        false,
    ))
}
