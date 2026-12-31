// codechi:test zit
use super::{BatchReport, StoreBatch};
use crate::database::test_store::{edge, file, node, reference, writer};
use ::shared::EdgeKind;

#[test]
fn writes_pending_references_and_maintains_filled_search_counts() {
    let call = edge("a", "b", EdgeKind::Calls, Some(2));
    let batch = StoreBatch {
        nodes: &[
            node("a", "Old", "a.ts", 1),
            node("b", "Save", "b.ts", 2),
            node("a", "Load", "a.ts", 3),
            node("c", "", "a.ts", 4),
        ],
        edges: &[call.clone(), call],
        references: &[
            reference("a", "util.get", "a.ts"),
            reference("b", "api.put", "b.ts"),
        ],
        files: &[file("a.ts", "ha"), file("b.ts", "hb")],
    };
    for (pending, lengths) in [(true, 0), (false, 2)] {
        let (_dir, store) = writer("cold-batch");
        store.set_metadata("search_counts_pending", "1", 0).unwrap();
        if !pending {
            store.fill_search_counts().unwrap();
        }
        assert_eq!(
            store.write_cold_batch(&batch).unwrap(),
            BatchReport {
                nodes: 2,
                nodes_skipped: 2,
                edges: 1,
                duplicate_edges: 1,
                references: 2,
                files: 2,
            },
            "pending={pending}"
        );
        let db = rusqlite::Connection::open(store.path()).unwrap();
        for (sql, count) in [
            ("SELECT count(*) FROM nodes WHERE (id,name) IN (('a','Load'),('b','Save'))", 2),
            ("SELECT count(*) FROM edges WHERE source='a' AND target='b' AND kind='calls'", 1),
            ("SELECT count(*) FROM unresolved_refs WHERE status='pending' AND (from_node_id,member_tail) IN (('a','get'),('b','put'))", 2),
            ("SELECT count(*) FROM files WHERE (path,content_hash) IN (('a.ts','ha'),('b.ts','hb'))", 2),
            ("SELECT count(*) FROM search_lengths", lengths),
        ] {
            let actual = db.query_row(sql, [], |row| row.get::<_, i64>(0)).unwrap();
            assert_eq!(actual, count, "pending={pending}: {sql}");
        }
    }
}
