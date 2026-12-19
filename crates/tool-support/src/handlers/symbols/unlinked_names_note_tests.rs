// codechi:test rit
use super::unlinked_names_note::unlinked_names_note;
use crate::handlers::test_graph::{graph_project, symbol};
use ::shared::{EdgeKind, NodeKind, ReferenceKind, UnresolvedReference};

macro_rules! note_cases {
    ($($name:ident: $failed:expr, $expected:expr;)*) => {$(
        #[test]
        fn $name() {
            let nodes = [
                symbol("first", NodeKind::Function, "target", "src/a.rs", 1),
                symbol("other", NodeKind::Function, "other", "src/b.rs", 1),
                symbol("second", NodeKind::Function, "target", "src/c.rs", 1),
            ];
            let fixture = graph_project(stringify!($name), &nodes, &[]);
            if $failed {
                let db = ::store::location::database_path(fixture.root());
                let references = [UnresolvedReference {
                    from_node_id: "first".into(),
                    reference_name: "module.target".into(),
                    reference_kind: ReferenceKind::Edge(EdgeKind::Calls),
                    line: 24,
                    column: 1,
                    file_path: Some("src/lib.rs".into()),
                    language: None,
                    candidates: None,
                    row_id: None,
                    ..Default::default()
                }];
                let writer = ::store::Store::open_writer(&db).unwrap();
                writer.write_batch(&::store::StoreBatch { references: &references, ..Default::default() }).unwrap();
                writer.close().unwrap();
                let connection = rusqlite::Connection::open(db).unwrap();
                connection.execute("UPDATE unresolved_refs SET status = 'failed', name_tail = 'target'", []).unwrap();
            }
            assert_eq!(unlinked_names_note(&fixture.open(), &nodes).unwrap(), $expected);
        }
    )*};
}

note_cases! {
    zit_unlinked_names_note_distinct_names_in_order: true,
        "> 1 reference named \"target, other\" was not linked to any definition; it may be a caller:\n> - src/lib.rs:24";
    zit_unlinked_names_note_no_failed_references: false, "";
}

#[test]
fn zit_unlinked_names_note_returns_store_read_error() {
    let nodes = [symbol("target", NodeKind::Function, "target", "src/target.rs", 1)];
    let fixture = graph_project("unlinked-names-read-failure", &nodes, &[]);
    let project = fixture.open();
    let connection = rusqlite::Connection::open(::store::location::database_path(fixture.root())).unwrap();
    connection.execute("DROP TABLE unresolved_refs", []).unwrap();
    assert!(unlinked_names_note(&project, &nodes).is_err());
}
