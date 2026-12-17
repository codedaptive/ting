#[path = "support/index.rs"]
mod support_index;

use search_writer::SearchWriter;
use search_rank::SearchOptions;
use ::shared_model::FileRecord;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use graph_lookup::SymbolLookupHost;
use graph_reader::contracts::rows::file;
use shared_model::fixtures::node;

use graph_store::StoreLookupHost;
use support_index::TestIndex;

fn function(id: &str, name: &str, path: &str) -> Node {
    node(id, NodeKind::Function, name, name, path, Language::Rust, 1)
}

fn nodes() -> Vec<Node> {
    vec![
        function("a", "signInWithGoogle", "src/a.rs"),
        function("b", "signIn", "src/b.rs"),
        Node { docstring: Some("draws the widget".into()), ..function("c", "render", "src/c.rs") },
    ]
}

fn host(index: &TestIndex) -> StoreLookupHost {
    StoreLookupHost::open(&index.folder().join(::store_location::DATABASE_FILENAME), SearchOptions::default()).unwrap()
}

fn ids(nodes: &[Node]) -> Vec<&str> {
    nodes.iter().map(|n| n.id.as_str()).collect()
}

#[test]
fn names_come_from_the_store() {
    let index = TestIndex::new("host-names", &nodes(), &[], &[]);
    assert_eq!(ids(&host(&index).nodes_by_name("signIn")), ["b"]);
}

#[test]
fn the_search_falls_back_without_a_sidecar_and_uses_one_once_written() {
    let index = TestIndex::new("host-search", &nodes(), &[], &[]);
    let host = host(&index);
    // No sidecar: LIKE finds both by substring, the exact name first after rescoring.
    assert_eq!(ids(&host.search_nodes("signIn", 10)), ["b", "a"]);
    // Only FTS reads docstrings.
    assert!(host.search_nodes("widget", 10).is_empty());
    let mut writer = SearchWriter::open(&index.folder().join(::store_location::DATABASE_FILENAME)).unwrap();
    writer.rebuild(&nodes()).unwrap();
    assert_eq!(ids(&host.search_nodes("widget", 10)), ["c"]);
    assert!(host.take_search_error().is_none());
}

#[test]
fn a_file_flagged_generated_or_named_like_one_is_generated() {
    let flagged = FileRecord { generated: Some(true), ..file("src/payroll.go", Language::Go) };
    let files = [flagged, file("src/plain.go", Language::Go)];
    let index = TestIndex::new("host-generated", &[], &[], &files);
    let host = host(&index);
    let paths = ["src/payroll.go".to_string(), "src/plain.go".to_string()];
    let is_generated = host.generated_file_predicate(&paths);
    assert!(is_generated("src/payroll.go"));
    assert!(!is_generated("src/plain.go"));
    assert!(is_generated("api/rpc.pb.go"));
    assert!(!is_generated("src/unlisted.go"));
}

use graph_store::StoreGraph;
use store_kit::StoreError;

#[test]
fn a_missing_index_is_no_index_and_stays_missing() {
    let index = TestIndex::new("open-missing", &[], &[], &[]);
    let path = index.folder().join("absent.db");
    let opened = StoreGraph::open(&path);
    assert!(matches!(opened, Err(StoreError::NoIndex { .. })));
    assert!(!path.exists());
}

#[test]
fn stored_edges_respect_line_order_and_kind_filters() {
    use graph_reader::GraphReader;
    use shared_model::EdgeKind::{Calls, References};
    let rows = nodes();
    let edges = [
        graph_reader::contracts::rows::edge("a", "b", Calls, Some(6)),
        graph_reader::contracts::rows::edge("a", "b", References, Some(2)),
        graph_reader::contracts::rows::edge("a", "b", Calls, Some(3)),
    ];
    let index = TestIndex::new("edge-order", &rows, &edges, &[]);
    assert_eq!(index.graph.outgoing_edges("a", &[Calls]), [edges[2].clone(), edges[0].clone()]);
    assert_eq!(index.graph.incoming_edges("b", &[References]), [edges[1].clone()]);
    assert!(index.graph.take_error().is_none());
}

#[test]
fn lookup_host() {
    let flagged = FileRecord { generated: Some(true), ..file("src/send.go", Language::Go) };
    let rows = [node("send", NodeKind::Function, "Send", "Send", &flagged.path, Language::Go, 1)];
    let index = TestIndex::new("lookup-host", &rows, &[], &[flagged]);
    graph_lookup::contracts::host(&host(&index));
}
