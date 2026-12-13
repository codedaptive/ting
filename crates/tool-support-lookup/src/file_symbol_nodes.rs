//! `file_symbol_nodes`: the symbol nodes of one indexed file, in line order.

use graph::graph::reader::GraphReader;
use shared::{Node, NodeKind};

/// The nodes `nodes_by_file` gives for `path`, less file, import and export nodes, ordered by start line. The sort
/// is stable, so nodes on one line keep `nodes_by_file`'s order.
pub fn file_symbol_nodes<G: GraphReader + ?Sized>(graph: &G, path: &str) -> Vec<Node> {
    let mut nodes = graph.nodes_by_file(path);
    nodes.retain(|n| !matches!(n.kind, NodeKind::File | NodeKind::Import | NodeKind::Export));
    nodes.sort_by_key(|n| n.start_line);
    nodes
}
