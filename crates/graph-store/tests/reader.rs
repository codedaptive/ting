use graph_reader::contracts;

fn reader(dir: &shared::test_support::TempDir, nodes: Vec<shared_model::Node>, edges: Vec<shared_model::Edge>, files: Vec<shared_model::FileRecord>) -> graph_store::StoreGraph {
    let path = dir.join("reader.db");
    let writer = store_handle::Store::open_writer(&path).unwrap();
    writer.write_batch(&graph_data::StoreBatch { nodes: &nodes, edges: &edges, files: &files, ..Default::default() }).unwrap();
    writer.close().unwrap();
    graph_store::StoreGraph::open(&path).unwrap()
}

#[test]
fn outgoing_edges_sort_by_kind_text_then_target_line_column() {
    let dir = shared::test_support::TempDir::new("reader-contract");
    contracts::outgoing_edges_sort_by_kind_text_then_target_line_column(|n, e, f| reader(&dir, n, e, f));
}

#[test]
fn incoming_edges_sort_by_kind_then_source() {
    let dir = shared::test_support::TempDir::new("reader-contract");
    contracts::incoming_edges_sort_by_kind_then_source(|n, e, f| reader(&dir, n, e, f));
}

#[test]
fn node_lists_use_the_fork_orders() {
    let dir = shared::test_support::TempDir::new("reader-contract");
    contracts::node_lists_use_the_fork_orders(|n, e, f| reader(&dir, n, e, f));
}

#[test]
fn file_dependencies_follow_every_edge_kind_but_contains() {
    let dir = shared::test_support::TempDir::new("reader-contract");
    contracts::file_dependencies_follow_every_edge_kind_but_contains(|n, e, f| reader(&dir, n, e, f));
}

#[test]
fn copybooks() {
    let dir = shared::test_support::TempDir::new("reader-contract");
    contracts::copybooks(|n, e, f| reader(&dir, n, e, f));
}
