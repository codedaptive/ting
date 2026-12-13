//! `rust_value_effects`: read trailing await and Option/Result extraction steps before typing a value.

use crate::rust_trailing_call::rust_trailing_call;
use resolve_rust_tokens::split_rust_top_level;
use resolve_rust_types::rust_path_head;
use resolve_rust_types::RustWrittenType;

pub(crate) fn rust_value_effects(value: &str) -> (&str, usize, usize) {
    let mut v = value.trim();
    let mut unwraps = 0;
    let mut awaits = 0;
    loop {
        let before = v;
        if let Some(rest) = v.strip_suffix(".await") {
            v = rest.trim_end();
            awaits += 1;
        }
        if let Some(rest) = v.strip_suffix('?') {
            v = rest.trim_end();
            unwraps += 1;
        }
        if let Some((callee, _)) = rust_trailing_call(v) {
            if let Some(rest) = callee
                .strip_suffix(".unwrap")
                .or_else(|| callee.strip_suffix(".expect"))
            {
                v = rest.trim_end();
                unwraps += 1;
            }
        }
        if before == v {
            break;
        }
    }
    (v, unwraps, awaits)
}

/// `rust_unwrapped`: Result and Option unwraps retain the type's declaration site.
pub(crate) fn rust_unwrapped(
    mut written: RustWrittenType,
    times: usize,
) -> Option<RustWrittenType> {
    for _ in 0..times {
        let (_, name, args) = rust_path_head(&written.text)?;
        if !matches!(name.as_str(), "Result" | "Option") {
            return None;
        }
        written.text = split_rust_top_level(&args, b',').first()?.to_string();
    }
    Some(written)
}
