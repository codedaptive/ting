// codechi:test zit
use super::write_cold_references;
use crate::database::test_store::{reference, writer};

#[test]
fn keeps_references_in_input_order_with_status_and_tails() {
    let (_dir, store) = writer("cold-refs");
    let refs = [reference("a", "util.get", "a.ts"), reference("a", "lazy-import:./pages/Team.vue", "a.ts")];
    let counts = store.merge_cold_shard(|shard| {
        Ok((
            write_cold_references(shard, &refs, true)?,
            write_cold_references(shard, &refs[1..], false)?,
        ))
    }).unwrap();
    assert_eq!(counts, (2, 1));
    let db = rusqlite::Connection::open(store.path()).unwrap();
    let mut stmt = db.prepare("SELECT status,name_tail,member_tail,module_parked,copy_ordinal FROM unresolved_refs ORDER BY rowid").unwrap();
    let mut rows = stmt.query([]).unwrap();
    for (status, tail, member, parked) in [
        ("failed", "get", "get", 0),
        ("failed", "module:Team", "vue", 1),
        ("pending", "", "vue", 0),
    ] {
        let row = rows.next().unwrap().unwrap();
        assert_eq!(row.get::<_, String>(0).unwrap(), status);
        assert_eq!(row.get::<_, String>(1).unwrap(), tail);
        assert_eq!(row.get::<_, String>(2).unwrap(), member);
        assert_eq!(row.get::<_, i64>(3).unwrap(), parked);
        assert_eq!(row.get::<_, Option<i64>>(4).unwrap(), None);
    }
    assert!(rows.next().unwrap().is_none());
}
