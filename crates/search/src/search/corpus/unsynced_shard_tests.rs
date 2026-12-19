// codechi:test rit
use ::shared::test_support::TempDir;
use persistence_kit::Storage;

use super::corpus_test_support::sqlite_objects;
use super::sidecar_storage::sidecar_storage;
use super::unsynced_shard::unsynced_shard;

#[test]
fn rit_unsynced_shard_creates_the_table_outside_wal_mode() {
    let dir = TempDir::new("unsynced-shard");
    let storage = sidecar_storage(&dir.join("sidecar.db"), 1.0).unwrap();
    let path = dir.join("test.shard");
    let shard = unsynced_shard(
        path.to_str().unwrap(),
        storage.configuration(),
        "CREATE TABLE sample(id INTEGER)",
    )
    .unwrap();
    shard.close().unwrap();
    assert_eq!(&std::fs::read(&path).unwrap()[18..20], &[1, 1]);
    assert_eq!(sqlite_objects(&path, "table"), ["sample"]);
}
