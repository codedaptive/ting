// codechi:test zit
use super::write_cold_files;
use crate::database::test_store::{file, writer};

#[test]
fn counts_input_but_keeps_last_hash_per_sorted_path() {
    let (_dir, store) = writer("cold-files");
    let files = [file("b.ts", "old"), file("b.ts", "hb"), file("a.ts", "ha")];
    assert_eq!(store.merge_cold_shard(|shard| write_cold_files(shard, &files)).unwrap(), 3);
    let db = rusqlite::Connection::open(store.path()).unwrap();
    let rows: String = db.query_row("SELECT group_concat(path || ':' || content_hash) FROM (SELECT * FROM files ORDER BY rowid)", [], |row| row.get(0)).unwrap();
    assert_eq!(rows, "a.ts:ha,b.ts:hb");
}
