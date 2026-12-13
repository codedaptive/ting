//! `prefer_call_site_file`: put the candidates declared in the call site's own file first.

use shared_model::Node;

/// When a name is ambiguous across files, the candidates declared in the call site's own file come first, the rest
/// keep their order (fork `preferCallSiteFile`, #1079). Unchanged when there are fewer than two candidates or none
/// share the call site's file.
pub fn prefer_call_site_file(nodes: Vec<Node>, call_site_file: &str) -> Vec<Node> {
    if nodes.len() < 2 || !nodes.iter().any(|n| n.file_path == call_site_file) {
        return nodes;
    }
    let (mut same, other): (Vec<Node>, Vec<Node>) = nodes
        .into_iter()
        .partition(|n| n.file_path == call_site_file);
    same.extend(other);
    same
}
