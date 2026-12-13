//! `rust_call_value_type`: value types from method signatures, a bare local's clone and written constructors.

use crate::rust_local_type::rust_local_type;
use crate::rust_method_return::rust_method_return;
use crate::rust_path_return::rust_path_return;
use crate::rust_value_effects::rust_unwrapped;
use crate::rust_value_type::rust_value_type;
use resolve_scope_data::RustScopes;
use resolve_base_cache::owned_captures;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;
use regex::Regex;
use std::sync::LazyLock;

/// A trailing turbofish (`::<T>`) with no parentheses inside it, at the end of a callee path.
static TRAILING_TURBOFISH: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"::<[^()]*>$"));

pub(crate) fn rust_call_value_type(
    call: (&str, &str),
    effects: (usize, usize),
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    let (callee, args) = call;
    let (unwraps, awaits) = effects;
    if let Some(m) = owned_captures(
        r"^([\s\S]+?)\s*\.\s*([a-z_]\w*)\s*(?:::\s*<([^()]*)>)?$",
        callee,
    ) {
        // `x.clone()` is a value of `x`'s type, for a bare local only; any other receiver
        // reaches `clone` as a method (fork 4fdda779 name-matcher.ts:12517-12521).
        if m[2] == "clone"
            && args.trim().is_empty()
            && owned_captures(r"^[a-z_]\w*$", &m[1]).is_some()
        {
            return rust_unwrapped(rust_local_type(&m[1], at, scopes, r, cx, depth)?, unwraps);
        }
        return rust_method_return(
            &m[1],
            &m[2],
            (!m[3].is_empty()).then_some(m[3].as_str()),
            unwraps,
            awaits,
            at,
            scopes,
            r,
            cx,
            depth,
        );
    }
    let normalized = TRAILING_TURBOFISH
        .as_ref()
        .ok()?
        .replace(callee, "")
        .split_whitespace()
        .collect::<String>();
    if let Some(m) = owned_captures(
        r"^(?:(?:std|alloc)::(?:boxed|rc|sync)::)?(Box|Rc|Arc)::(?:new|pin|from)$",
        &normalized,
    ) {
        let mut held = rust_value_type(args, at, scopes, r, cx, depth + 1)?;
        if unwraps > 0 {
            return None;
        }
        held.wrappers.insert(0, m[1].clone());
        return Some(held);
    }
    if normalized
        .rsplit("::")
        .next()?
        .starts_with(char::is_uppercase)
    {
        return rust_constructor_type(&normalized, at, unwraps, r);
    }
    rust_path_return(&normalized, at, unwraps, r, cx)
}

/// A tuple struct (`Wrapper(x)`) or a variant (`Message::Text(s)`, `Some(x)`): the type it
/// builds (fork 4fdda779 name-matcher.ts:12503-12507). `Some`, `Ok` and `Err` alone are the
/// prelude's variants; a SCREAMING_CASE last segment names a constant, not a type.
fn rust_constructor_type(
    callee: &str,
    at: usize,
    unwraps: usize,
    r: &UnresolvedRef,
) -> Option<RustWrittenType> {
    let mut parts: Vec<_> = callee.split("::").collect();
    let last = *parts.last()?;
    let text = match (parts.len(), last) {
        (1, "Some") => "Option<_>".to_string(),
        (1, "Ok" | "Err") => "Result<_, _>".to_string(),
        _ if last.len() > 1 && owned_captures(r"^[A-Z][A-Z0-9_]*$", last).is_some() => {
            return None
        }
        _ => {
            if parts.len() > 1 && parts[parts.len() - 2].starts_with(char::is_uppercase) {
                parts.pop();
            }
            parts.join("::")
        }
    };
    rust_unwrapped(
        RustWrittenType {
            text,
            file: r.file_path.clone(),
            at,
            ..Default::default()
        },
        unwraps,
    )
}
