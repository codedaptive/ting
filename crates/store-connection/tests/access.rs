use persistence_kit::{BackendConfiguration, EstateConfiguration, RowKey, SchemaDeclaration, SqliteStorage, Storage};
use shared::test_support::TempDir;
use std::path::Path;
use store_connection::Database;
use store_kit::StoreError;
use store_schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};
/// A raw Kit connection to `path`, as a second process would hold one.
fn kit(path: &Path, busy_timeout_secs: f64) -> SqliteStorage {
    let backend =
        BackendConfiguration::Sqlite { path: path.to_str().expect("utf-8 path").to_string(), busy_timeout_secs };
    SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend)).expect("a Kit connection")
}

#[test]
fn a_reader_never_creates_an_index_or_accepts_writes() {
    let dir = TempDir::new("missing");
    let path = dir.join("absent.db");
    assert!(matches!(Database::open_reader(&path), Err(StoreError::NoIndex { .. })));
    assert!(!path.exists());
    drop(Database::open_writer(&path).unwrap());
    let reader = Database::open_reader(&path).unwrap();
    assert!(matches!(reader.write_transaction(|_| Ok(())), Err(StoreError::ReadOnly)));
}
#[test]
fn the_reader_checks_the_version_recorded_under_the_stores_kit_id() {
    let dir = TempDir::new("kit-version");
    // A Kit file of another kit: the store's version reads 0.
    let foreign = dir.join("foreign.db");
    kit(&foreign, 1.0).open(&SchemaDeclaration::new("someone.else", 3, vec![])).expect("open");
    assert!(matches!(Database::open_reader(&foreign), Err(StoreError::SchemaVersion { found: 0, .. })));
    // A store a newer Ting recorded at a later version, with none of this version's tables.
    let newer = SchemaDeclaration::new(STORE_KIT_ID, STORE_SCHEMA_VERSION + 1, vec![]);
    kit(&dir.join("index.db"), 1.0).open(&newer).expect("record a newer version");
    let found = STORE_SCHEMA_VERSION + 1;
    assert!(
        matches!(Database::open_reader(&dir.join("index.db")), Err(StoreError::SchemaVersion { found: f, .. }) if f == found)
    );
    assert!(
        matches!(Database::open_writer(&dir.join("index.db")), Err(StoreError::SchemaVersion { found: f, .. }) if f == found)
    );
    // The writer refused before the Kit's open: no table of this version was written into the newer file.
    let rows = kit(&dir.join("index.db"), 1.0).row_store();
    assert!(rows.count("nodes", None).is_err(), "the writer wrote its tables into a newer file");
}

#[test]
fn zit_a_write_behind_another_writers_transaction_is_busy_and_fails_fast() {
    use std::time::{Duration, Instant};

    let dir = TempDir::new("busy-write");
    let path = dir.join("index.db");
    let first = Database::open_writer(&path).unwrap();
    let second = Database::open_writer_with_busy_timeout(&path, Duration::from_millis(100)).unwrap();
    let write = || second.write_transaction(|_| Ok(()));
    first
        .write_transaction(|_| {
            let start = Instant::now();
            let error = write().expect_err("the first writer holds the lock");
            assert!(error.is_busy(), "{error:?}");
            assert!(start.elapsed() < Duration::from_secs(5), "{:?}", start.elapsed());
            Ok(())
        })
        .unwrap();
    write().expect("the lock is free again");
}

#[test]
fn zit_a_store_with_a_corrupt_first_page_is_unreadable() {
    let dir = TempDir::new("reader-corrupt");
    let path = dir.join("corrupt.db");
    Database::open_writer(&path).unwrap().close().unwrap();
    let mut bytes = std::fs::read(&path).unwrap();
    // Leave the header intact but give the first b-tree page an invalid type.
    bytes[100] = 0;
    std::fs::write(&path, bytes).unwrap();
    let fixture = store_kit::kit_storage(&path, 1.0).err().expect("malformed first page").to_string();
    assert!(fixture.contains("malformed") && !fixture.contains("file is not a database"), "{fixture}");
    let error = Database::open_reader(&path).err().expect("a corrupt store is refused");
    assert!(matches!(error, StoreError::Unreadable { .. }), "{error:?}");
}
