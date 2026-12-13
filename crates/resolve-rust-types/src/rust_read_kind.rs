//! `rust_read_kind`: a written type names a type, bounds, outside value or unread projection.

use resolve_base_cache::owned_captures;
use crate::rust_generic_bounds::rust_generic_bounds;
use crate::rust_is_primitive_type::rust_is_primitive_type;
use crate::rust_path_head::rust_path_head;
use crate::rust_self_type::rust_self_type;
use crate::rust_type_kind::RustTypeKind;
use crate::rust_written_type::RustWrittenType;
use resolve_rust_scope::rust_scopes_of;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

fn traits(text: &str) -> Vec<String> {
    split_rust_top_level(text, b'+')
        .into_iter()
        .filter(|b| !b.starts_with(['\'', '?']))
        .filter(|b| {
            !rust_path_head(b).is_some_and(|(_, n, _)| {
                matches!(
                    n.as_str(),
                    "Send" | "Sync" | "Unpin" | "Sized" | "Copy" | "UnwindSafe" | "RefUnwindSafe"
                )
            })
        })
        .map(String::from)
        .collect()
}

pub(crate) fn rust_read_kind(
    text: &str,
    written: &RustWrittenType,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustTypeKind {
    if let Some(kind) = shape_kind(text) {
        return kind;
    }
    let Some((path, name, args)) = rust_path_head(text) else {
        return RustTypeKind::Unread;
    };
    if path
        .first()
        .is_some_and(|p| p == "Self" || rust_generic_bounds(p, written, cx).is_some())
    {
        return RustTypeKind::Unread;
    }
    if !path.is_empty() {
        return RustTypeKind::Named { name, path, args };
    }
    bare_kind(name, args, written, r, cx)
}

/// What a type's shape alone says: nothing written, a `dyn` or `impl` bound list, a tuple, slice, pointer or fn
/// pointer. `None` for a path, which lookup decides.
fn shape_kind(text: &str) -> Option<RustTypeKind> {
    if matches!(text, "" | "_" | "!") {
        return Some(RustTypeKind::Unread);
    }
    if let Some(m) = owned_captures(r"^(dyn|impl)\s+([\s\S]+)$", text) {
        let ts = traits(&m[2]);
        return Some(if ts.is_empty() {
            RustTypeKind::Outside(m[1].clone())
        } else {
            RustTypeKind::Traits(ts)
        });
    }
    if text.starts_with(['(', '[', '*']) || text.starts_with("fn(") || text.starts_with("fn (") {
        return Some(RustTypeKind::Outside(text[..1].to_string()));
    }
    None
}

fn bare_kind(
    name: String,
    args: String,
    written: &RustWrittenType,
    r: &UnresolvedRef,
    cx: RustCx,
) -> RustTypeKind {
    if name == "Self" {
        return self_kind(written, r, cx);
    }
    if written.opaque.contains(&name) {
        return RustTypeKind::Unread;
    }
    if let Some(known) = written.bounds.get(&name) {
        return RustTypeKind::Traits(traits(&known.text));
    }
    if let Some(bounds) = rust_generic_bounds(&name, written, cx) {
        let ts = traits(&bounds.join(" + "));
        return if ts.is_empty() {
            RustTypeKind::Unread
        } else {
            RustTypeKind::Traits(ts)
        };
    }
    if rust_is_primitive_type(&name) {
        return RustTypeKind::Outside(name);
    }
    RustTypeKind::Named {
        name,
        path: vec![],
        args,
    }
}

fn self_kind(written: &RustWrittenType, r: &UnresolvedRef, cx: RustCx) -> RustTypeKind {
    if let Some(name) = &written.self_ty {
        return RustTypeKind::Named {
            name: name.clone(),
            path: vec![],
            args: String::new(),
        };
    }
    let mut site = r.clone();
    site.file_path = written.file.clone();
    if let Some(scopes) = rust_scopes_of(&written.file, cx) {
        site.line = u32::try_from(scopes.line_starts.partition_point(|s| *s <= written.at))
            .unwrap_or(r.line);
    }
    match rust_self_type(&site, cx) {
        Some((name, path, _, false)) => RustTypeKind::Named {
            name,
            path,
            args: String::new(),
        },
        Some((name, _, _, true)) => RustTypeKind::Traits(vec![name]),
        None => RustTypeKind::Unread,
    }
}
