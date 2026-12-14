use graph_reader::contracts;

#[test]
fn outgoing_edges_sort_by_kind_text_then_target_line_column() {
    contracts::outgoing_edges_sort_by_kind_text_then_target_line_column(graph_memory::InMemoryGraph::new);
}

#[test]
fn incoming_edges_sort_by_kind_then_source() {
    contracts::incoming_edges_sort_by_kind_then_source(graph_memory::InMemoryGraph::new);
}

#[test]
fn node_lists_use_the_fork_orders() {
    contracts::node_lists_use_the_fork_orders(graph_memory::InMemoryGraph::new);
}

#[test]
fn file_dependencies_follow_every_edge_kind_but_contains() {
    contracts::file_dependencies_follow_every_edge_kind_but_contains(graph_memory::InMemoryGraph::new);
}

#[test]
fn copybooks() {
    contracts::copybooks(graph_memory::InMemoryGraph::new);
}
