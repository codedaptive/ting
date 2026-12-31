// codechi:test zit
use crate::database::test_store::{edge, file, node, reference, writer};
use crate::ColdResolvedReport;
use ::shared::EdgeKind;

#[test]
fn merges_graph_and_counts_duplicates_against_earlier_groups() {
    let (_dir, store) = writer("cold-resolved");
    let nodes = [node("a", "GetUser", "a.ts", 1), node("b", "Save", "b.ts", 2), node("", "Bad", "a.ts", 3)];
    let call = edge("a", "b", EdgeKind::Calls, Some(2));
    let report = store.write_cold_resolved(&nodes, &[call.clone(), call.clone()],
        &[call, edge("b", "a", EdgeKind::References, None)],
        &[reference("a", "util.missing", "a.ts")],
        &[file("a.ts", "old"), file("b.ts", "hb"), file("a.ts", "ha")]).unwrap();
    assert_eq!(report, ColdResolvedReport {
        nodes: 2, nodes_skipped: 1, extracted_edges: 1, resolved_edges: 1,
        resolved_duplicate_edges: 1, failed_references: 1, files: 3,
    });
    store.write_cold_resolved(&[node("c", "Next", "b.ts", 5)], &[], &[], &[], &[]).unwrap();
    let db = rusqlite::Connection::open(store.path()).unwrap();
    for (sql, count) in [
        ("SELECT count(*) FROM nodes WHERE (id,row_id) IN (('a',1),('b',2),('c',3))", 3),
        ("SELECT count(*) FROM name_segment_vocab WHERE name='GetUser' AND segment IN ('get','user')", 2),
        ("SELECT count(*) FROM edges WHERE (source,target,kind) IN (('a','b','calls'),('b','a','references'))", 2),
        ("SELECT count(*) FROM unresolved_refs WHERE status='failed' AND name_tail='missing' AND from_node_id='a'", 1),
        ("SELECT count(*) FROM files WHERE content_hash IN ('ha','hb')", 2),
    ] {
        assert_eq!(db.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap(), count, "{sql}");
    }
}
