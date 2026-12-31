// codechi:test zit
use super::write_cold_edges;
use crate::database::test_store::{edge, writer};
use ::shared::EdgeKind;

#[test]
fn counts_by_group_and_orders_unique_edges_by_identity() {
    let (_dir, store) = writer("cold-edges");
    let call = edge("a", "b", EdgeKind::Calls, None);
    let mut at_column = call.clone();
    at_column.column = Some(0);
    let first = [edge("b", "a", EdgeKind::Calls, None), call.clone(), call.clone()];
    let second = [edge("a", "b", EdgeKind::References, None), call, at_column,
        edge("a", "b", EdgeKind::Calls, Some(0))];
    let counts = store.merge_cold_shard(|shard| write_cold_edges(shard, &[&first, &[], &second])).unwrap();
    assert_eq!(counts, [(2, 1), (0, 0), (3, 1)]);
    let db = rusqlite::Connection::open(store.path()).unwrap();
    let mut stmt = db.prepare("SELECT source,target,kind,line,col,ref_name,ref_name_tail,ref_member_tail FROM edges ORDER BY id").unwrap();
    let mut rows = stmt.query([]).unwrap();
    for (source, target, kind, line, col) in [
        ("a", "b", "calls", -1, -1),
        ("a", "b", "calls", -1, 0),
        ("a", "b", "calls", 0, -1),
        ("a", "b", "references", -1, -1),
        ("b", "a", "calls", -1, -1),
    ] {
        let row = rows.next().unwrap().unwrap();
        assert_eq!(row.get::<_, String>(0).unwrap(), source);
        assert_eq!(row.get::<_, String>(1).unwrap(), target);
        assert_eq!(row.get::<_, String>(2).unwrap(), kind);
        assert_eq!(row.get::<_, i64>(3).unwrap(), line);
        assert_eq!(row.get::<_, i64>(4).unwrap(), col);
        for index in 5..8 {
            assert_eq!(row.get::<_, Option<String>>(index).unwrap(), None);
        }
    }
    assert!(rows.next().unwrap().is_none());
}
