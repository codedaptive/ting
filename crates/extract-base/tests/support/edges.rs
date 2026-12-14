use crate::test_tables::TestTables;
use ::kernel::buffers::EdgeRow;
use ::kernel::buffers::NONE;
use ::shared_model::Edge;
use ::shared_model::EdgeKind;
use ::shared_model::Provenance;
use extract_base::KernelError;
use extract_base::decode::decode_tables;

use shared_model::Language;

fn decode_one(mut t: TestTables, row: EdgeRow) -> Result<Edge, KernelError> {
    t.tables.push_edge(&row);
    let file = t.plain_node(0, "a.go", "file:a.go");
    let item = t.plain_node(7, "f", "function:1");
    t.tables.push_node(&file);
    t.tables.push_node(&item);
    Ok(decode_tables(&t.finish(), "lib/a.go", Language::Go)?.edges.remove(0))
}

#[test]
fn edge_endpoints_and_metadata_follow_the_wire_layout() {
    let t = TestTables::default();
    let row = t.plain_edge(0, 1, 0);
    let edge = decode_one(t, row).unwrap();
    assert_eq!(edge.source, "file:a.go");
    assert_eq!(edge.target, "function:1");
    assert_eq!(edge.kind, EdgeKind::Contains);
    assert_eq!((edge.line, edge.column, edge.provenance), (None, None, None));
    assert_eq!(edge.metadata, None);

    let mut t = TestTables::default();
    let mut row = t.plain_edge(NONE, NONE, 1);
    row.source_id_str = t.arena.put("method:9");
    row.target_id_str = t.arena.put("function:8");
    row.line = 12;
    row.column = 0;
    row.provenance = 1;
    row.metadata_json = t.arena.put(r#"{"via":"x","n":2}"#);
    let edge = decode_one(t, row).unwrap();
    assert_eq!((edge.source.as_str(), edge.target.as_str()), ("method:9", "function:8"));
    assert_eq!(edge.kind, EdgeKind::Calls);
    assert_eq!((edge.line, edge.column), (Some(12), Some(0)));
    assert_eq!(edge.provenance, Some(Provenance::TreeSitter));
    let metadata = edge.metadata.unwrap();
    assert_eq!(metadata["via"], "x");
    assert_eq!(metadata["n"], 2);

    let expected = [
        None,
        Some(Provenance::TreeSitter),
        Some(Provenance::Scip),
        Some(Provenance::Heuristic),
        None,
    ];
    for (byte, want) in expected.into_iter().enumerate() {
        let t = TestTables::default();
        let mut row = t.plain_edge(0, 1, 0);
        row.provenance = byte as u8;
        assert_eq!(decode_one(t, row).unwrap().provenance, want, "provenance byte {byte}");
    }
}

#[test]
fn invalid_edge_kinds_and_non_object_metadata_fail_decoding() {
    let t = TestTables::default();
    let row = t.plain_edge(0, 1, 13);
    assert!(matches!(decode_one(t, row), Err(KernelError::Decode(_))));

    let mut t = TestTables::default();
    let mut row = t.plain_edge(0, 1, 0);
    row.metadata_json = t.arena.put("[1]");
    assert!(matches!(decode_one(t, row), Err(KernelError::Decode(_))));
}
