//! `rust_iterated_element`: std iterator adapters preserve or project declared collection items.

use crate::rust_trailing_call::rust_trailing_call;
use crate::rust_value_type::rust_value_type;
use resolve_rust_tokens::split_rust_top_level;
use resolve_scope_data::RustScopes;
use resolve_base_cache::owned_captures;
use resolve_rust_types::rust_is_std_wrapper_path;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::RustWrittenType;
use resolve_rust_context::RustCx;
use resolve_base_model::types::UnresolvedRef;

pub(crate) fn rust_iterated_element(
    iter: &str,
    at: usize,
    scopes: &RustScopes,
    r: &UnresolvedRef,
    cx: RustCx,
    depth: usize,
) -> Option<RustWrittenType> {
    let mut v = iter
        .trim()
        .trim_start_matches('&')
        .trim_start()
        .trim_start_matches("mut ");
    let mut steps = Vec::new();
    // Bound adapter-chain scanning to eight attempts; longer unread chains provide no inferred element.
    for _ in 0..8 {
        if let Some(value) = rust_value_type(v, at, scopes, r, cx, depth + 1) {
            return item(value, &steps, cx);
        }
        let (callee, _) = rust_trailing_call(v)?;
        let (base, method) = callee.rsplit_once('.')?;
        if !matches!(
            method.trim(),
            "iter"
                | "iter_mut"
                | "into_iter"
                | "drain"
                | "rev"
                | "copied"
                | "cloned"
                | "skip"
                | "take"
                | "step_by"
                | "peekable"
                | "by_ref"
                | "fuse"
                | "keys"
                | "into_keys"
                | "values"
                | "values_mut"
                | "into_values"
                | "enumerate"
        ) {
            return None;
        }
        steps.push(method.trim());
        v = base.trim();
    }
    None
}

fn item(mut value: RustWrittenType, steps: &[&str], cx: RustCx) -> Option<RustWrittenType> {
    let numbered = steps.contains(&"enumerate");
    let projection = steps.iter().find(|s| {
        matches!(
            **s,
            "keys" | "into_keys" | "values" | "values_mut" | "into_values"
        )
    });
    let text = item_text(&value.text);
    let element = if let Some(inner) = text.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
        split_rust_top_level(inner, b';').first()?.to_string()
    } else if let Some(m) = owned_captures(
        r"^(?:impl|dyn)\s+(?:[\w:]+::)?(?:Iterator|IntoIterator|DoubleEndedIterator|ExactSizeIterator)\s*<([\s\S]+)>",
        &text,
    ) {
        owned_captures(r"\bItem\s*=\s*([\s\S]+)", &m[1])?[1]
            .trim()
            .to_string()
    } else {
        crate::rust_collection_item::rust_collection_item(&text, projection.copied(), cx)?
    };
    value.text = if numbered {
        format!("(usize, {element})")
    } else {
        element
    };
    value.wrappers.clear();
    Some(value)
}

fn item_text(text: &str) -> String {
    let mut text = text.trim().to_string();
    // Keep collection heuristics bounded on deeply nested syntax with six reference/wrapper peeling passes.
    for _ in 0..6 {
        let before = text.clone();
        if let Some(m) = owned_captures(r"^&\s*(?:'\w+\s+)?(?:mut\s+)?", &text) {
            text = text[m[0].len()..].trim().to_string();
        }
        // Peel listed wrappers at bare or std/alloc/core roots by spelling, not by proven declaration identity.
        // Keep rustItemOf's no-leading-`::` restriction here (11240); the typed reader accepts that spelling.
        if let Some((path, name, args)) = rust_path_head(&text) {
            if !text.starts_with("::")
                && rust_is_std_wrapper_path(&path)
                && matches!(
                    name.as_str(),
                    "Box"
                        | "Rc"
                        | "Arc"
                        | "Cow"
                        | "Ref"
                        | "RefMut"
                        | "MutexGuard"
                        | "RwLockReadGuard"
                        | "RwLockWriteGuard"
                )
            {
                text = split_rust_top_level(&args, b',')
                    .into_iter()
                    .filter(|a| !a.starts_with('\''))
                    .collect::<Vec<_>>()
                    .join(", ");
            }
        }
        if text == before {
            break;
        }
    }
    text
}
