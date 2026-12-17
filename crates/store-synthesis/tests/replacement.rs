use graph_data::StoreBatch;
use shared::test_support::TempDir;
use shared_model::{Edge, EdgeKind, FileRecord, Language};
use store_connection::Database;
use store_kit::StoreError;
use store_synthesis::{has_synthesized_edges_touching_file, replace_synthesized_edges, was_synthesis_input};

#[test]
fn registration_sites_and_inputs_follow_the_replacement() {
    let dir = TempDir::new("synthesis");
    let path = dir.join("index.db");
    let db = Database::open_writer(&path).unwrap();
    let file = FileRecord {
        path: "site.rs".into(), content_hash: "h".into(), language: Language::Rust,
        size: 1, modified_at: 1, indexed_at: 1, node_count: 0, errors: None, generated: None,
    };
    store_writes::write_batch(&db, &StoreBatch { files: &[file], ..Default::default() }).unwrap();
    let edge = Edge {
        source: "a".into(), target: "b".into(), kind: EdgeKind::Calls, line: Some(1), column: None,
        provenance: None, metadata: Some([
            ("synthesizedBy".into(), false.into()), ("registeredAt".into(), "site.rs:1".into())
        ].into_iter().collect()),
    };
    let report = replace_synthesized_edges(&db, &[edge.clone(), edge], &["site.rs", "site.rs", "absent"]).unwrap();
    assert_eq!((report.inserted_edges, report.duplicate_edges, report.inputs), (1, 1, 1));
    assert!(was_synthesis_input(&db, "site.rs").unwrap());
    assert!(!was_synthesis_input(&db, "absent").unwrap());
    assert!(has_synthesized_edges_touching_file(&db, "site.rs").unwrap());
    assert!(!has_synthesized_edges_touching_file(&db, "site").unwrap());
    let reader = Database::open_reader(&path).unwrap();
    assert!(matches!(replace_synthesized_edges(&reader, &[], &[]), Err(StoreError::ReadOnly)));
    assert!(was_synthesis_input(&reader, "site.rs").unwrap());
    assert_eq!(replace_synthesized_edges(&db, &[], &[]).unwrap().removed_edges, 1);
    assert!(!was_synthesis_input(&db, "site.rs").unwrap());
    assert!(!has_synthesized_edges_touching_file(&db, "site.rs").unwrap());
}
