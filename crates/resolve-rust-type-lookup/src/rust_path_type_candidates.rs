//! `rust_path_type_candidates`: prefer module-walk identities, then the written module names.

use resolve_rust_context::rust_project_crates;
use resolve_rust_layout::rust_module_path;
use resolve_rust_lookup::rust_walked_items;
use resolve_rust_context::RustCx;
use shared_model::Node;

pub(crate) fn rust_path_type_candidates(
    mut nodes: Vec<Node>,
    segments: &[String],
    real: &str,
    file: &str,
    at: usize,
    cx: RustCx,
) -> Vec<Node> {
    let mut path = segments.to_vec();
    path.push(real.to_string());
    if let Some(walked) = rust_walked_items(&path, file, at, cx) {
        let named: Vec<_> = nodes
            .iter()
            .filter(|n| walked.iter().any(|w| w.id == n.id))
            .cloned()
            .collect();
        if !named.is_empty() {
            return named;
        }
    }
    let crates = rust_project_crates(cx);
    let modules: Vec<_> = segments
        .iter()
        .map(String::as_str)
        .filter(|s| !matches!(*s, "crate" | "self" | "super") && !crates.contains(*s))
        .collect();
    let within: Vec<_> = nodes
        .iter()
        .filter(|n| {
            let mut k = 0;
            for m in rust_module_path(&n.file_path) {
                if modules.get(k) == Some(&m) {
                    k += 1;
                }
            }
            k == modules.len()
        })
        .cloned()
        .collect();
    if !within.is_empty() {
        nodes = within;
    }
    nodes
}
