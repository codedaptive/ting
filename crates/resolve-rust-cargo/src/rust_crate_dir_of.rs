//! `rust_crate_dir_of`: the directory of the crate a file is in.

use crate::rust_crate_graph::RustCrateGraph;

/// The directory of the crate `file_path` is in: the deepest crate directory that holds it, else the root package's
/// (`""`), else `None` for a file in no crate the manifests name (the fork's `rustCrateDirOf`).
pub fn rust_crate_dir_of(file_path: &str, graph: &RustCrateGraph) -> Option<String> {
    let mut best: Option<&str> = graph.crates.contains_key("").then_some("");
    for dir in graph.crates.keys().filter(|d| !d.is_empty()) {
        let holds = file_path.strip_prefix(dir.as_str()).is_some_and(|rest| rest.starts_with('/'));
        if holds && best.is_none_or(|b| dir.len() > b.len()) {
            best = Some(dir);
        }
    }
    best.map(String::from)
}
