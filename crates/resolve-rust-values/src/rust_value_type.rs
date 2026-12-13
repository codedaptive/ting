//! `rust_value_type`: only written construction, binding and return-type evidence types a value.

use crate::rust_call_value_type::rust_call_value_type;
use crate::rust_field_value::rust_field_value;
use crate::rust_group_is_whole::rust_group_is_whole;
use crate::rust_local_type::rust_local_type;
use crate::rust_trailing_call::rust_trailing_call;
use crate::rust_value_effects::rust_unwrapped;
use resolve_rust_tokens::split_rust_top_level;
use resolve_scope_data::RustScopes;
use resolve_base_cache::owned_captures;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub fn rust_value_type(
    value: &str,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    // Share a recursion budget across bindings, fields and call returns to stop cyclic initializer evidence.
    if depth > 3 {
        return None;
    }
    let (v, unwraps, awaits) = crate::rust_value_effects::rust_value_effects(value);
    let v = v
        .trim_start_matches('&')
        .trim_start()
        .trim_start_matches("mut ")
        .trim_start();
    let local = |text: String| RustWrittenType {
        text,
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    if let Some(text) = literal_type(v) {
        return Some(local(text.to_string()));
    }
    // A parenthesized value is a group or a tuple only when its first `(` closes at the end (fork 4fdda779
    // name-matcher.ts:12484-12488); `(f)(a, b)` has no type.
    if v.starts_with('(') {
        if !rust_group_is_whole(v) {
            return None;
        }
        let inner = &v[1..v.len() - 1];
        if split_rust_top_level(inner, b',').len() == 1 && !inner.trim_end().ends_with(',') {
            return rust_unwrapped(
                rust_value_type(inner, at, scopes, r, cx, depth + 1)?,
                unwraps,
            );
        }
        return Some(local("()".into()));
    }
    if let Some(call) = rust_trailing_call(v) {
        return rust_call_value_type(call, (unwraps, awaits), at, scopes, r, cx, depth);
    }
    if let Some(m) = owned_captures(r"^([\s\S]+?)\s*\.\s*([A-Za-z_]\w*|\d+)$", v) {
        return rust_unwrapped(
            rust_field_value(&m[1], &m[2], at, scopes, r, cx, depth)?,
            unwraps,
        );
    }
    if let Some(m) = owned_captures(
        r"^((?:[A-Za-z_]\w*\s*::\s*)*[A-Z]\w*)\s*(?:::\s*<[^{}]*>\s*)?\{",
        v,
    ) {
        return rust_unwrapped(local(constructed_type(&m[1])), unwraps);
    }
    path_value(v, unwraps, at, scopes, r, cx, depth)
}

/// A bare or `::` path value (fork 4fdda779 name-matcher.ts:12533-12542). One segment starting `[a-z_]` is a
/// local binding's type. A last segment that is not uppercase-initial, or is a SCREAMING_CASE constant longer
/// than one character, has no type. Bare `None` is `Option<_>`; a unit variant `A::B` is its enum `A`; both are
/// taken as written, without `?`/`.unwrap()` peeling, as the fork does. Any other path is the type it names.
fn path_value(
    v: &str,
    unwraps: usize,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    owned_captures(r"^[A-Za-z_]\w*(?:\s*::\s*[A-Za-z_]\w*)*$", v)?;
    let segments: Vec<_> = v.split("::").map(str::trim).collect();
    let last = *segments.last()?;
    if segments.len() == 1 && last.starts_with(|c: char| c.is_ascii_lowercase() || c == '_') {
        return rust_unwrapped(rust_local_type(last, at, scopes, r, cx, depth)?, unwraps);
    }
    if !last.starts_with(|c: char| c.is_ascii_uppercase())
        || (last.len() > 1 && owned_captures(r"^[A-Z][A-Z0-9_]*$", last).is_some())
    {
        return None;
    }
    let local = |text: String| RustWrittenType {
        text,
        file: r.file_path.clone(),
        at,
        ..Default::default()
    };
    if segments.len() == 1 && last == "None" {
        return Some(local("Option<_>".into()));
    }
    if segments.len() >= 2
        && segments[segments.len() - 2].starts_with(|c: char| c.is_ascii_uppercase())
    {
        return Some(local(segments[..segments.len() - 1].join("::")));
    }
    rust_unwrapped(local(segments.join("::")), unwraps)
}

fn constructed_type(path: &str) -> String {
    let mut parts: Vec<_> = path.split("::").map(str::trim).collect();
    if parts.len() > 1 && parts[parts.len() - 2].starts_with(char::is_uppercase) {
        parts.pop();
    }
    parts.join("::")
}

/// The type of a whole literal value (fork 4fdda779 name-matcher.ts:12481-12483): a string, char or byte literal,
/// a number, a boolean, a closure or an array is `()`, nothing the project declares; a `vec!` is `Vec<_>` and a
/// `format!` is `String`. Each but a closure must span the whole value, so `"a".to_string()` or `[1].len()` is not one. The
/// number class is ASCII, as the fork's JavaScript `\d` and `\w` are.
fn literal_type(v: &str) -> Option<&'static str> {
    if owned_captures(
        r##"^(?:[bc]?r#*)?"[^"]*"#*$|^b?'[^']*'$|^-?[0-9][0-9A-Za-z_.]*$|^(?:true|false)$|^(?:move\s+)?\|"##,
        v,
    )
    .is_some()
        || (v.starts_with('[') && rust_group_is_whole(v))
    {
        return Some("()");
    }
    owned_captures(r"^(?:vec|format)\s*!\s*[\[({]", v)?;
    if !rust_group_is_whole(&v[v.find(['[', '(', '{'])?..]) {
        return None;
    }
    Some(if v.starts_with("vec") { "Vec<_>" } else { "String" })
}
