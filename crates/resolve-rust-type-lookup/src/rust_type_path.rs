//! `rust_type_path`: expand use bindings into path segments, an unaliased name and a bare-use flag.

use resolve_rust_lookup::rust_use_path;
use resolve_rust_context::RustCx;

pub(crate) fn rust_type_path(
    name: &str,
    path: &[String],
    file: &str,
    at: usize,
    cx: RustCx,
) -> (Vec<String>, String, bool) {
    if path.is_empty() {
        if let Some(bound) = rust_use_path(name, file, Some(at), cx).filter(|p| p.len() > 1) {
            if let Some((real, segments)) = bound.split_last() {
                return (segments.to_vec(), real.clone(), true);
            }
        }
        return (vec![], name.to_string(), false);
    }
    let mut segments = path.to_vec();
    if let Some(head) = rust_use_path(&segments[0], file, Some(at), cx) {
        segments.splice(..1, head);
    }
    (segments, name.to_string(), false)
}
