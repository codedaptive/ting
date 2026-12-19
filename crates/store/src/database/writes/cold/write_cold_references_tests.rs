// codechi:test zit
use super::write_cold_references;
use crate::database::test_store::{reference, writer};

#[test]
fn keeps_failed_rows_in_input_order_with_both_tails() {
    let (_dir, store) = writer("cold-refs");
    let refs = [reference("a", "util.get", "a.ts"), reference("a", "lazy-import:./pages/Team.vue", "a.ts")];
    assert_eq!(store.merge_cold_shard(|shard| write_cold_references(shard, &refs)).unwrap(), 2);
    let db = rusqlite::Connection::open(store.path()).unwrap();
    let mut stmt = db.prepare("SELECT status,name_tail,member_tail,module_parked,copy_ordinal FROM unresolved_refs ORDER BY rowid").unwrap();
    let mut rows = stmt.query([]).unwrap();
    for (tail, member, parked) in [("get", "get", 0), ("module:Team", "vue", 1)] {
        let row = rows.next().unwrap().unwrap();
        assert_eq!(row.get::<_, String>(0).unwrap(), "failed");
        assert_eq!(row.get::<_, String>(1).unwrap(), tail);
        assert_eq!(row.get::<_, String>(2).unwrap(), member);
        assert_eq!(row.get::<_, i64>(3).unwrap(), parked);
        assert_eq!(row.get::<_, Option<i64>>(4).unwrap(), None);
    }
    assert!(rows.next().unwrap().is_none());
}
