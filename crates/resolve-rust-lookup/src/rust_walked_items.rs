//! `rust_walked_items`: declarations reached through a module path, in discovery order.

use resolve_rust_modules::rust_module_at;
use resolve_rust_items::rust_use_path_items;
use resolve_rust_context::RustCx;
use shared_model::Node;
use std::collections::HashSet;

/// The module walk's items; `None` preserves its distinction from an authoritative empty result.
pub fn rust_walked_items(
    path: &[String],
    file: &str,
    at: usize,
    cx: RustCx,
) -> Option<Vec<Node>> {
    rust_use_path_items(path, &rust_module_at(file, at, cx), cx, &mut HashSet::new())
}
