use ::shared::{EdgeKind, NodeKind, ReferenceKind, UnresolvedReference};
use tool_support_arguments::test_graph::{graph_project, symbol};
use tool_support_lookup::unlinked_names_note;

#[test]
fn failed_references_use_the_callers_path_and_sort_each_site_once() {
    let nodes = [
        symbol("first", NodeKind::Function, "target", "src/a.rs", 1),
        symbol("other", NodeKind::Function, "other", "src/b.rs", 1),
        symbol("second", NodeKind::Function, "target", "src/c.rs", 1),
    ];
    let fixture = graph_project("unlinked", &nodes, &[]);
    assert!(unlinked_names_note(&fixture.open(), &nodes).unwrap().is_empty());
    let db = store::location::database_path(fixture.root());
    let references =
        [(24, Some("src/lib.rs")), (10, None), (2, Some(""))].map(|(line, path)| UnresolvedReference {
            from_node_id: "first".into(),
            reference_name: "target".into(),
            reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
            line,
            column: 1,
            file_path: path.map(str::to_owned),
            language: None,
            candidates: None,
            row_id: None,
        });
    let writer = store::Store::open_writer(&db).unwrap();
    writer.write_batch(&store::StoreBatch { references: &references, ..Default::default() }).unwrap();
    writer.close().unwrap();
    let connection = rusqlite::Connection::open(db).unwrap();
    connection.execute("UPDATE unresolved_refs SET status = 'failed', name_tail = 'target'", []).unwrap();
    let project = fixture.open();
    let sites = tool_support_lookup::unlinked_reference_sites(&project, &["target"]).unwrap();
    assert_eq!(sites, [("src/a.rs".into(), 2), ("src/a.rs".into(), 10), ("src/lib.rs".into(), 24)]);
    let note = unlinked_names_note(&project, &nodes).unwrap();
    assert!(note.contains("target, other") && !note.contains("other, target"), "{note}");
}

#[test]
fn unlinked_names_note_returns_store_read_error() {
    let nodes = [symbol("target", NodeKind::Function, "target", "src/target.rs", 1)];
    let fixture = graph_project("unlinked-names-read-failure", &nodes, &[]);
    let project = fixture.open();
    let connection = rusqlite::Connection::open(::store::location::database_path(fixture.root())).unwrap();
    connection.execute("DROP TABLE unresolved_refs", []).unwrap();
    assert!(unlinked_names_note(&project, &nodes).is_err());
}
