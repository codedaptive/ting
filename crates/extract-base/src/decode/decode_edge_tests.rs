// codechi:test rit
use super::decode_edge::decode_edge;
use super::test_tables::TestTables;
use ::kernel::buffers::EdgeRow;
use ::kernel::buffers::EDGE_ROW_SIZE;
use ::kernel::buffers::NONE;
use crate::KernelError;
use ::shared::Edge;
use ::shared::EdgeKind;
use ::shared::Provenance;

fn ids() -> Vec<String> {
    vec!["file:a.go".to_string(), "function:1".to_string()]
}

fn decode_one(mut t: TestTables, row: EdgeRow) -> Result<Edge, KernelError> {
    t.tables.push_edge(&row);
    let out = t.finish();
    decode_edge(&out.edges[..EDGE_ROW_SIZE], &out.arena, &ids())
}

#[test]
fn row_indexes_resolve_to_node_ids_and_optionals_stay_absent() {
    let t = TestTables::default();
    let row = t.plain_edge(0, 1, 0);
    let edge = decode_one(t, row).unwrap();
    assert_eq!(edge.source, "file:a.go");
    assert_eq!(edge.target, "function:1");
    assert_eq!(edge.kind, EdgeKind::Contains);
    assert_eq!((edge.line, edge.column, edge.provenance), (None, None, None));
    assert_eq!(edge.metadata, None);
}

#[test]
fn id_strings_line_column_provenance_and_metadata_decode() {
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
}

#[test]
fn provenance_bytes_follow_the_layout_table() {
    let expected = [None, Some(Provenance::TreeSitter), Some(Provenance::Scip), Some(Provenance::Heuristic), None];
    for (byte, want) in expected.into_iter().enumerate() {
        let t = TestTables::default();
        let mut row = t.plain_edge(0, 1, 0);
        row.provenance = byte as u8;
        assert_eq!(decode_one(t, row).unwrap().provenance, want, "provenance byte {byte}");
    }
}

#[test]
fn a_kind_past_the_edge_kind_table_is_a_decode_error() {
    let t = TestTables::default();
    let row = t.plain_edge(0, 1, 13);
    assert!(matches!(decode_one(t, row), Err(KernelError::Decode(_))));
}

#[test]
fn metadata_that_is_not_a_json_object_is_a_decode_error() {
    let mut t = TestTables::default();
    let mut row = t.plain_edge(0, 1, 0);
    row.metadata_json = t.arena.put("[1]");
    assert!(matches!(decode_one(t, row), Err(KernelError::Decode(_))));
}
