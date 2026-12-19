// codechi:test rit
use ::shared::test_support::TempDir;
use persistence_kit::{Storage, TypedValue};

use super::insert_rows_chunked::insert_chunks;
use super::sidecar_storage::sidecar_storage;
use super::unsynced_shard::unsynced_shard;

#[test]
fn rit_insert_rows_chunked_writes_every_item_and_pulses_per_chunk() {
    let dir = TempDir::new("insert-chunks");
    let storage = sidecar_storage(&dir.join("sidecar.db"), 1.0).unwrap();
    let path = dir.join("test.shard");
    let shard = unsynced_shard(
        path.to_str().unwrap(),
        storage.configuration(),
        "CREATE TABLE sample(id INTEGER)",
    )
    .unwrap();
    let mut pulses = 0;
    insert_chunks(
        &shard,
        "sample",
        &["id"],
        &[4, 1, 5, 2, 3],
        2,
        |&id| vec![TypedValue::Int(id)],
        &mut || pulses += 1,
    )
    .unwrap();
    shard.close().unwrap();
    assert_eq!(pulses, 3);
    let db = rusqlite::Connection::open(path).unwrap();
    let mut query = db.prepare("SELECT id FROM sample ORDER BY id").unwrap();
    let ids = query.query_map([], |row| row.get::<_, i64>(0)).unwrap();
    assert_eq!(ids.collect::<Result<Vec<_>, _>>().unwrap(), [1, 2, 3, 4, 5]);
}
