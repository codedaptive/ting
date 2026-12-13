//! `rust_use_path`: the innermost written use binding, including outside dependencies.

use crate::rust_use_bindings::rust_use_bindings;
use resolve_rust_context::RustCx;

/// Written use paths as in the fork's `rustUsePath`: a function-local use shadows the outer one.
pub fn rust_use_path(
    name: &str,
    file: &str,
    at: Option<usize>,
    cx: RustCx,
) -> Option<Vec<String>> {
    let bindings = rust_use_bindings(file, cx)?;
    let mut best = None;
    let mut best_open = None;
    for binding in bindings.get(name)? {
        let block = binding.block;
        let visible = match (at, block) {
            (None, b) => b.is_none(),
            (Some(at), Some((open, close))) => at > open && at < close,
            (Some(_), None) => true,
        };
        // Only a deeper block replaces a binding; the first in one scope preserves discovery order.
        if !visible || (best.is_some() && block.map(|b| b.0) <= best_open) {
            continue;
        }
        best = Some(binding.path.clone());
        best_open = block.map(|b| b.0);
    }
    best
}
