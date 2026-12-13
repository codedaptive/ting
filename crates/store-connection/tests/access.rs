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
